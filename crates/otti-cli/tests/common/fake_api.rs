#![allow(
    dead_code,
    reason = "each test binary uses a different subset of shared test helpers"
)]

//! Scripted fake API for agentless enrollment and refresh flow tests.

use std::sync::Mutex;

use otti_api::{JoinRequest, JoinResponse, JoinTokenCreateRequest, Report, TokenCreateResponse};
use otti_cli::agentless::ProxyApi;
use otti_cli::api::ApiError;

/// One call recorded by the fake proxy API.
#[derive(Debug, Clone, PartialEq)]
pub enum FakeApiCall {
    /// A join-token creation call.
    CreateJoinToken {
        /// Admin token sent by the CLI.
        admin_token: String,
        /// Request body sent by the CLI.
        request: JoinTokenCreateRequest,
    },
    /// A join exchange call.
    ExchangeJoinToken {
        /// Single-use join token sent by the CLI.
        join_token: String,
        /// Request body sent by the CLI.
        request: JoinRequest,
    },
    /// A report upload call.
    PutReport {
        /// Collect token sent by the CLI.
        collect_token: String,
        /// Report sent by the CLI.
        report: Box<Report>,
    },
}

/// Fake proxy API that records every call and returns scripted responses.
pub struct FakeProxyApi {
    join_token_response: TokenCreateResponse,
    join_response: JoinResponse,
    put_report_error: Option<ApiError>,
    calls: Mutex<Vec<FakeApiCall>>,
}

impl FakeProxyApi {
    /// Builds a fake API with the scripted create and join responses.
    pub fn new(join_token_response: TokenCreateResponse, join_response: JoinResponse) -> Self {
        Self {
            join_token_response,
            join_response,
            put_report_error: None,
            calls: Mutex::new(Vec::new()),
        }
    }

    /// Makes the next report upload fail with `error`.
    pub fn with_put_report_error(mut self, error: ApiError) -> Self {
        self.put_report_error = Some(error);
        self
    }

    /// Returns every call the fake API has received.
    pub fn get_calls(&self) -> Vec<FakeApiCall> {
        self.calls.lock().expect("calls lock").clone()
    }

    /// Returns every report upload call the fake API has received.
    pub fn get_report_calls(&self) -> Vec<(String, Report)> {
        self.get_calls()
            .into_iter()
            .filter_map(|call| match call {
                FakeApiCall::PutReport {
                    collect_token,
                    report,
                } => Some((collect_token, *report)),
                _ => None,
            })
            .collect()
    }
}

impl ProxyApi for FakeProxyApi {
    fn create_join_token(
        &self,
        admin_token: &str,
        request: &JoinTokenCreateRequest,
    ) -> Result<TokenCreateResponse, ApiError> {
        self.calls
            .lock()
            .expect("calls lock")
            .push(FakeApiCall::CreateJoinToken {
                admin_token: admin_token.to_owned(),
                request: request.clone(),
            });
        Ok(self.join_token_response.clone())
    }

    fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError> {
        self.calls
            .lock()
            .expect("calls lock")
            .push(FakeApiCall::ExchangeJoinToken {
                join_token: join_token.to_owned(),
                request: request.clone(),
            });
        Ok(self.join_response.clone())
    }

    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError> {
        self.calls
            .lock()
            .expect("calls lock")
            .push(FakeApiCall::PutReport {
                collect_token: collect_token.to_owned(),
                report: Box::new(report.clone()),
            });
        match &self.put_report_error {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }
}
