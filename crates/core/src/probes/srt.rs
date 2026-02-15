use super::{failure, ProbeFailureClass, ProbeResponse, ProbeResult};

pub const SRT_LOGIN_ENDPOINT: &str = "https://app.srail.or.kr:443/apb/selectListApb01080_n.do";
pub const SRT_USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 15; SM-S912N Build/AP3A.240905.015.A2; wv) AppleWebKit/537.36(KHTML, like Gecko) Version/4.0 Chrome/136.0.7103.125 Mobile Safari/537.36SRT-APP-Android V.2.0.38";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrtHandshakeProfile {
    pub user_agent: String,
    pub accept: String,
    pub login_referer: String,
}

impl Default for SrtHandshakeProfile {
    fn default() -> Self {
        Self {
            user_agent: SRT_USER_AGENT.to_string(),
            accept: "application/json".to_string(),
            login_referer: "https://app.srail.or.kr:443/main/main.do".to_string(),
        }
    }
}

pub trait SrtHandshakeTransport {
    fn post_login_probe(
        &self,
        endpoint: &str,
        headers: &[(String, String)],
        form: &[(String, String)],
    ) -> Result<ProbeResponse, String>;
}

pub fn probe_srt_handshake<T: SrtHandshakeTransport>(
    transport: &T,
    profile: &SrtHandshakeProfile,
) -> ProbeResult {
    if !profile.user_agent.contains("SRT-APP-Android") {
        return Err(failure(
            "SRT",
            ProbeFailureClass::InvalidFingerprintProfile,
            "SRT User-Agent profile does not match Android app fingerprint",
        ));
    }

    if profile.accept.trim() != "application/json" {
        return Err(failure(
            "SRT",
            ProbeFailureClass::InvalidFingerprintProfile,
            "SRT Accept header profile must be application/json",
        ));
    }

    let headers = vec![
        ("User-Agent".to_string(), profile.user_agent.clone()),
        ("Accept".to_string(), profile.accept.clone()),
    ];
    let form = vec![
        ("auto".to_string(), "Y".to_string()),
        ("check".to_string(), "Y".to_string()),
        ("page".to_string(), "menu".to_string()),
        ("deviceKey".to_string(), "-".to_string()),
        ("customerYn".to_string(), "".to_string()),
        ("login_referer".to_string(), profile.login_referer.clone()),
        ("srchDvCd".to_string(), "1".to_string()),
        ("srchDvNm".to_string(), "0000000000".to_string()),
        (
            "hmpgPwdCphd".to_string(),
            "invalid-probe-password".to_string(),
        ),
    ];

    let response = transport
        .post_login_probe(SRT_LOGIN_ENDPOINT, &headers, &form)
        .map_err(|detail| failure("SRT", ProbeFailureClass::TransportError, detail))?;

    if matches!(response.status, 403 | 429) {
        return Err(failure(
            "SRT",
            ProbeFailureClass::AntiBotRejected,
            format!("SRT login probe blocked with status {}", response.status),
        ));
    }

    if response.body.contains("Your IP Address Blocked") {
        return Err(failure(
            "SRT",
            ProbeFailureClass::AntiBotRejected,
            "SRT returned an IP-blocked marker",
        ));
    }

    if response.body.contains("\"MSG\"") || response.body.contains("\"userMap\"") {
        return Ok(super::ProbeSuccess {
            provider: "SRT",
            detail: format!(
                "SRT handshake accepted with status {} and login response marker",
                response.status
            ),
        });
    }

    Err(failure(
        "SRT",
        ProbeFailureClass::UnexpectedPayload,
        "SRT payload missing expected login markers",
    ))
}
