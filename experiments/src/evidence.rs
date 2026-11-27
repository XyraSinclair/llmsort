//! Exact evidence for a benchmark run: every provider exchange, as handed to
//! the gateway and as it came back, one JSON line each, written and flushed
//! as it happens so a stopped run keeps what it paid for.
//!
//! The request is recorded as the gateway receives it: messages byte-exact,
//! sampling parameters as normalized by the caller. The provider adapter's
//! wire body and its internal retries are below this seam and are not
//! captured. A pairwise-cache hit makes no exchange and leaves no line.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::Mutex;

use chrono::{SecondsFormat, Utc};
use llmsort::gateway::{ChatGateway, ChatRequest, ChatResponse, ProviderError};
use serde_json::{json, Value};

/// Append-only JSONL sink for provider exchanges.
#[derive(Debug)]
pub struct EvidenceLog {
    /// The file and the next sequence number, under one lock so line order
    /// is sequence order.
    sink: Mutex<(BufWriter<File>, usize)>,
}

impl EvidenceLog {
    /// Create (truncate) the log at `path`.
    pub fn create(path: &Path) -> std::io::Result<Self> {
        Ok(Self {
            sink: Mutex::new((BufWriter::new(File::create(path)?), 0)),
        })
    }

    /// A benchmark whose evidence cannot be written must stop, not continue
    /// unrecorded.
    fn append(&self, mut line: Value) {
        let mut sink = self.sink.lock().expect("evidence log lock");
        line["seq"] = json!(sink.1);
        sink.1 += 1;
        writeln!(sink.0, "{line}")
            .and_then(|()| sink.0.flush())
            .expect("evidence log write");
    }
}

/// A gateway that forwards to `inner` and, when a log is attached, records
/// each exchange under the battery cell it belongs to.
pub struct Tap<'a> {
    pub inner: &'a dyn ChatGateway,
    pub log: Option<&'a EvidenceLog>,
    /// Battery slug.
    pub battery: &'a str,
    /// Battery block (`core`, `opposite`, `nuisance:bullet`, `orbit`, ...).
    pub block: String,
    /// Entity indices within the block's corpus.
    pub i: usize,
    pub j: usize,
}

#[async_trait::async_trait]
impl ChatGateway for Tap<'_> {
    async fn chat(&self, req: ChatRequest) -> Result<ChatResponse, ProviderError> {
        let Some(log) = self.log else {
            return self.inner.chat(req).await;
        };
        let request = json!({
            "provider": req.model.provider(),
            "model": req.model.model_id(),
            "messages": req.messages,
            "temperature": req.temperature,
            "max_tokens": req.max_tokens,
            "json_mode": req.json_mode,
            "logprobs": req.logprobs,
            "top_logprobs": req.top_logprobs,
            "reasoning": req.reasoning,
        });
        let started_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        let result = self.inner.chat(req).await;
        let (response, error) = match &result {
            Ok(r) => (
                json!({
                    "served_model": r.served_model,
                    "content": r.content,
                    "reasoning": r.reasoning,
                    "finish_reason": format!("{:?}", r.finish_reason),
                    "input_tokens": r.input_tokens,
                    "output_tokens": r.output_tokens,
                    "reasoning_tokens": r.reasoning_tokens,
                    "cache_read_tokens": r.cache_read_tokens,
                    "cost_nanodollars": r.cost_nanodollars,
                    "cost_is_estimate": r.cost_is_estimate,
                    "latency_ms": r.latency.as_millis() as u64,
                    "provider_call_id": r.provider_call_id,
                    "provider_request_id": r.provider_request_id,
                    "output_logprobs": r.output_logprobs,
                }),
                Value::Null,
            ),
            Err(e) => (Value::Null, json!(e.to_string())),
        };
        log.append(json!({
            "battery": self.battery,
            "block": self.block,
            "i": self.i,
            "j": self.j,
            "started_at": started_at,
            "request": request,
            "response": response,
            "error": error,
        }));
        result
    }
}
