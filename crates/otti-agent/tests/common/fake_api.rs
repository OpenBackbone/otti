#![allow(
    dead_code,
    reason = "each test binary uses a different subset of shared test helpers"
)]

//! Scripted in-memory API client for agent loop tests.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use otti_agent::api::{AgentApi, ApiError};
use otti_api::{Heartbeat, HeartbeatReply, JoinRequest, JoinResponse, Leaving, Report};
use tokio::sync::oneshot;

use super::CallGate;
use super::constant::JOIN_RESPONSE_JSON;

/// One call recorded by the fake API client.
#[derive(Debug, Clone, PartialEq)]
pub enum RecordedCall {
    /// A full report upload.
    Report(Box<Report>),
    /// A heartbeat.
    Heartbeat(Heartbeat),
    /// A leaving message.
    Leaving(Leaving),
}

struct ShutdownTrigger {
    call_count: usize,
    sender: oneshot::Sender<()>,
}

struct FakeAgentState {
    calls: Mutex<Vec<RecordedCall>>,
    heartbeat_replies: Mutex<VecDeque<Result<HeartbeatReply, ApiError>>>,
    report_results: Mutex<VecDeque<Result<(), ApiError>>>,
    leaving_results: Mutex<VecDeque<Result<(), ApiError>>>,
    shutdown_trigger: Mutex<Option<ShutdownTrigger>>,
    report_gate: Mutex<Option<Arc<CallGate>>>,
    heartbeat_gate: Mutex<Option<Arc<CallGate>>>,
}

/// Fake API client that records calls and returns scripted replies.
#[derive(Clone)]
pub struct FakeAgentApi {
    inner: Arc<FakeAgentState>,
}

impl FakeAgentApi {
    /// Builds an API client with successful default replies.
    pub fn new() -> Self {
        Self {
            inner: Arc::new(FakeAgentState {
                calls: Mutex::new(Vec::new()),
                heartbeat_replies: Mutex::new(VecDeque::new()),
                report_results: Mutex::new(VecDeque::new()),
                leaving_results: Mutex::new(VecDeque::new()),
                shutdown_trigger: Mutex::new(None),
                report_gate: Mutex::new(None),
                heartbeat_gate: Mutex::new(None),
            }),
        }
    }

    /// Makes every report upload wait at `gate` before it is recorded.
    pub fn set_report_gate(&self, gate: Arc<CallGate>) {
        *self.inner.report_gate.lock().expect("report gate lock") = Some(gate);
    }

    /// Makes every heartbeat wait at `gate` before it is recorded.
    pub fn set_heartbeat_gate(&self, gate: Arc<CallGate>) {
        *self
            .inner
            .heartbeat_gate
            .lock()
            .expect("heartbeat gate lock") = Some(gate);
    }

    /// Queues one heartbeat reply or error.
    pub fn push_heartbeat_reply(&self, reply: Result<HeartbeatReply, ApiError>) {
        self.inner
            .heartbeat_replies
            .lock()
            .expect("heartbeat replies lock")
            .push_back(reply);
    }

    /// Queues one report result or error.
    pub fn push_report_result(&self, result: Result<(), ApiError>) {
        self.inner
            .report_results
            .lock()
            .expect("report results lock")
            .push_back(result);
    }

    /// Queues one leaving result or error.
    pub fn push_leaving_result(&self, result: Result<(), ApiError>) {
        self.inner
            .leaving_results
            .lock()
            .expect("leaving results lock")
            .push_back(result);
    }

    /// Sends `shutdown` once `call_count` calls have been recorded.
    pub fn trigger_shutdown_after_calls(&self, call_count: usize, sender: oneshot::Sender<()>) {
        *self.inner.shutdown_trigger.lock().expect("shutdown lock") =
            Some(ShutdownTrigger { call_count, sender });
    }

    /// Returns a copy of every recorded call.
    pub fn get_calls(&self) -> Vec<RecordedCall> {
        self.inner.calls.lock().expect("calls lock").clone()
    }

    fn record_call(&self, call: RecordedCall) {
        let mut calls = self.inner.calls.lock().expect("calls lock");
        calls.push(call);
        let call_count = calls.len();
        drop(calls);
        self.fire_shutdown_when_due(call_count);
    }

    fn fire_shutdown_when_due(&self, call_count: usize) {
        let mut trigger = self.inner.shutdown_trigger.lock().expect("shutdown lock");
        let due = trigger
            .as_ref()
            .map(|trigger| call_count >= trigger.call_count)
            .unwrap_or(false);
        if !due {
            return;
        }
        if let Some(trigger) = trigger.take() {
            let _ = trigger.sender.send(());
        }
    }
}

impl Default for FakeAgentApi {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentApi for FakeAgentApi {
    fn exchange_join_token(
        &self,
        _join_token: &str,
        _request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError> {
        let response = serde_json::from_str(JOIN_RESPONSE_JSON).expect("join response fixture");
        Ok(response)
    }

    fn put_report(&self, _collect_token: &str, report: &Report) -> Result<(), ApiError> {
        let report_gate = self
            .inner
            .report_gate
            .lock()
            .expect("report gate lock")
            .clone();
        if let Some(gate) = report_gate {
            gate.wait_until_released();
        }
        self.record_call(RecordedCall::Report(Box::new(report.clone())));
        self.inner
            .report_results
            .lock()
            .expect("report results lock")
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn send_heartbeat(
        &self,
        _collect_token: &str,
        heartbeat: &Heartbeat,
    ) -> Result<HeartbeatReply, ApiError> {
        let heartbeat_gate = self
            .inner
            .heartbeat_gate
            .lock()
            .expect("heartbeat gate lock")
            .clone();
        if let Some(gate) = heartbeat_gate {
            gate.wait_until_released();
        }
        self.record_call(RecordedCall::Heartbeat(heartbeat.clone()));
        self.inner
            .heartbeat_replies
            .lock()
            .expect("heartbeat replies lock")
            .pop_front()
            .unwrap_or(Ok(HeartbeatReply {
                want_snapshot: false,
            }))
    }

    fn send_leaving(&self, _collect_token: &str, leaving: &Leaving) -> Result<(), ApiError> {
        self.record_call(RecordedCall::Leaving(leaving.clone()));
        self.inner
            .leaving_results
            .lock()
            .expect("leaving results lock")
            .pop_front()
            .unwrap_or(Ok(()))
    }
}
