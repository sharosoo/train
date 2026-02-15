use super::retry::RetryDirective;
use super::state_machine::{derive_state, ReservationSnapshot, ReservationState};
use crate::providers::ktx::{KtxError, KtxErrorKind};
use crate::providers::srt::SrtProviderError;

pub trait ProviderAdapter {
    fn provider_name(&self) -> &'static str;

    fn resolve_state(&self, snapshot: ReservationSnapshot) -> ReservationState {
        derive_state(snapshot)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SrtAdapter;

impl ProviderAdapter for SrtAdapter {
    fn provider_name(&self) -> &'static str {
        "SRT"
    }
}

impl SrtAdapter {
    pub fn classify_srt_error(&self, error: &SrtProviderError) -> RetryDirective {
        match error {
            SrtProviderError::Transport(message) => classify_srt_transport_message(message),
            SrtProviderError::NetFunnelRejected { .. } => RetryDirective::ClearSession,
            SrtProviderError::NetFunnelParse(_) | SrtProviderError::MissingNetFunnelKey => {
                RetryDirective::Retry
            }
            SrtProviderError::InvalidStation { .. } => RetryDirective::Abort,
        }
    }
}

fn classify_srt_transport_message(message: &str) -> RetryDirective {
    if message.contains("로그인 후 사용하십시오") {
        return RetryDirective::Reauthenticate;
    }

    if message.contains("정상적인 경로로 접근 부탁드립니다") {
        return RetryDirective::ClearSession;
    }

    if [
        "잔여석없음",
        "사용자가 많아 접속이 원활하지 않습니다",
        "예약대기 접수가 마감되었습니다",
        "예약대기자한도수초과",
    ]
    .iter()
    .any(|marker| message.contains(marker))
    {
        return RetryDirective::Retry;
    }

    RetryDirective::Abort
}

#[derive(Debug, Clone, Copy, Default)]
pub struct KtxAdapter;

impl ProviderAdapter for KtxAdapter {
    fn provider_name(&self) -> &'static str {
        "KTX"
    }
}

impl KtxAdapter {
    pub fn classify_ktx_error(&self, error: &KtxError) -> RetryDirective {
        match error.kind {
            KtxErrorKind::NeedToLogin => RetryDirective::Reauthenticate,
            KtxErrorKind::NoResults
            | KtxErrorKind::SoldOut
            | KtxErrorKind::Transport
            | KtxErrorKind::InvalidResponse
            | KtxErrorKind::NetFunnel => RetryDirective::Retry,
            KtxErrorKind::Korail => classify_ktx_korail_message(&error.message),
            KtxErrorKind::Crypto => RetryDirective::Abort,
        }
    }
}

fn classify_ktx_korail_message(message: &str) -> RetryDirective {
    if message.contains("Need to Login") {
        return RetryDirective::Reauthenticate;
    }

    if ["Sold out", "잔여석없음", "예약대기자한도수초과"]
        .iter()
        .any(|marker| message.contains(marker))
    {
        return RetryDirective::Retry;
    }

    RetryDirective::Abort
}
