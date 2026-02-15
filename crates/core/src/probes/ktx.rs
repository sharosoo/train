use super::{failure, ProbeFailureClass, ProbeResponse, ProbeResult};

pub const KTX_LOGIN_ENDPOINT: &str =
    "https://smart.letskorail.com:443/classes/com.korail.mobile.login.Login";
pub const KTX_USER_AGENT: &str =
    "Dalvik/2.1.0 (Linux; U; Android 14; SM-S912N Build/UP1A.231005.007)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxHandshakeProfile {
    pub user_agent: String,
    pub content_type: String,
    pub host: String,
    pub device: String,
    pub version: String,
}

impl Default for KtxHandshakeProfile {
    fn default() -> Self {
        Self {
            user_agent: KTX_USER_AGENT.to_string(),
            content_type: "application/x-www-form-urlencoded; charset=UTF-8".to_string(),
            host: "smart.letskorail.com".to_string(),
            device: "AD".to_string(),
            version: "240531001".to_string(),
        }
    }
}

pub trait KtxHandshakeTransport {
    fn post_login_probe(
        &self,
        endpoint: &str,
        headers: &[(String, String)],
        form: &[(String, String)],
    ) -> Result<ProbeResponse, String>;
}

fn validate_profile(profile: &KtxHandshakeProfile) -> Result<(), String> {
    let mut mismatches = Vec::new();

    if profile.user_agent.trim() != KTX_USER_AGENT {
        mismatches.push("User-Agent");
    }
    if profile.content_type.trim() != "application/x-www-form-urlencoded; charset=UTF-8" {
        mismatches.push("Content-Type");
    }
    if profile.host.trim() != "smart.letskorail.com" {
        mismatches.push("Host");
    }
    if profile.device.trim() != "AD" {
        mismatches.push("Device");
    }
    if profile.version.trim().is_empty() {
        mismatches.push("Version");
    }

    if mismatches.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "KTX fingerprint mismatch in {}",
            mismatches.join(", ")
        ))
    }
}

pub fn probe_ktx_handshake<T: KtxHandshakeTransport>(
    transport: &T,
    profile: &KtxHandshakeProfile,
) -> ProbeResult {
    if let Err(detail) = validate_profile(profile) {
        return Err(failure(
            "KTX",
            ProbeFailureClass::InvalidFingerprintProfile,
            detail,
        ));
    }

    let headers = vec![
        ("User-Agent".to_string(), profile.user_agent.clone()),
        ("Content-Type".to_string(), profile.content_type.clone()),
        ("Host".to_string(), profile.host.clone()),
    ];
    let form = vec![
        ("Device".to_string(), profile.device.clone()),
        ("Version".to_string(), profile.version.clone()),
        ("Key".to_string(), "korail1234567890".to_string()),
        ("txtMemberNo".to_string(), "probe-user".to_string()),
        ("txtPwd".to_string(), "probe-password".to_string()),
        ("txtInputFlg".to_string(), "2".to_string()),
        ("idx".to_string(), "0".to_string()),
    ];

    let response = transport
        .post_login_probe(KTX_LOGIN_ENDPOINT, &headers, &form)
        .map_err(|detail| failure("KTX", ProbeFailureClass::TransportError, detail))?;

    if matches!(response.status, 403 | 429) {
        return Err(failure(
            "KTX",
            ProbeFailureClass::AntiBotRejected,
            format!("KTX login probe blocked with status {}", response.status),
        ));
    }

    if response.body.contains("\"strResult\":\"SUCC\"")
        || response.body.contains("\"strResult\":\"FAIL\"")
    {
        return Ok(super::ProbeSuccess {
            provider: "KTX",
            detail: format!(
                "KTX handshake accepted with status {} and strResult marker",
                response.status
            ),
        });
    }

    Err(failure(
        "KTX",
        ProbeFailureClass::UnexpectedPayload,
        "KTX payload missing expected strResult marker",
    ))
}
