pub mod ktx;
pub mod srt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeResponse {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeFailureClass {
    InvalidFingerprintProfile,
    AntiBotRejected,
    TransportError,
    UnexpectedPayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeFailure {
    pub provider: &'static str,
    pub classification: ProbeFailureClass,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeSuccess {
    pub provider: &'static str,
    pub detail: String,
}

pub type ProbeResult = Result<ProbeSuccess, ProbeFailure>;

pub(crate) fn failure(
    provider: &'static str,
    classification: ProbeFailureClass,
    detail: impl Into<String>,
) -> ProbeFailure {
    ProbeFailure {
        provider,
        classification,
        detail: detail.into(),
    }
}
