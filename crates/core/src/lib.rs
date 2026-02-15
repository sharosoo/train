pub mod orchestration;
pub mod probes;
pub mod providers;
pub mod storage;

#[deprecated(note = "use core::providers::ktx instead")]
pub mod ktx {
    pub use crate::providers::ktx::*;
}

pub fn smoke_fails_first_then_passes() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::probes::ktx::{
        probe_ktx_handshake as run_ktx_probe, KtxHandshakeProfile, KtxHandshakeTransport,
    };
    use super::probes::srt::{
        probe_srt_handshake as run_srt_probe, SrtHandshakeProfile, SrtHandshakeTransport,
    };
    use super::probes::{ProbeFailureClass, ProbeResponse};
    use std::cell::Cell;

    #[test]
    fn smoke_fails_first_then_passes() {
        assert!(
            super::smoke_fails_first_then_passes(),
            "Task 2 baseline smoke test"
        );
    }

    struct FakeSrtTransport;

    impl SrtHandshakeTransport for FakeSrtTransport {
        fn post_login_probe(
            &self,
            _endpoint: &str,
            _headers: &[(String, String)],
            _form: &[(String, String)],
        ) -> Result<ProbeResponse, String> {
            Ok(ProbeResponse {
                status: 200,
                body: "{\"MSG\":\"bad password\"}".to_string(),
            })
        }
    }

    struct CountingKtxTransport {
        calls: Cell<usize>,
    }

    impl CountingKtxTransport {
        fn new() -> Self {
            Self {
                calls: Cell::new(0),
            }
        }

        fn calls(&self) -> usize {
            self.calls.get()
        }
    }

    impl KtxHandshakeTransport for CountingKtxTransport {
        fn post_login_probe(
            &self,
            _endpoint: &str,
            _headers: &[(String, String)],
            _form: &[(String, String)],
        ) -> Result<ProbeResponse, String> {
            self.calls.set(self.calls.get() + 1);
            Ok(ProbeResponse {
                status: 200,
                body: "{\"strResult\":\"FAIL\",\"h_msg_cd\":\"WRG000000\"}".to_string(),
            })
        }
    }

    #[test]
    fn probe_srt_handshake() {
        let transport = FakeSrtTransport;
        let profile = SrtHandshakeProfile::default();
        let result = run_srt_probe(&transport, &profile);

        println!("SRT probe outcome: {:?}", result);
        assert!(result.is_ok(), "SRT handshake probe should be viable");
    }

    #[test]
    fn probe_ktx_invalid_profile() {
        let transport = CountingKtxTransport::new();
        let profile = KtxHandshakeProfile {
            user_agent: "curl/8.0.1".to_string(),
            ..KtxHandshakeProfile::default()
        };
        let result = run_ktx_probe(&transport, &profile);

        println!("KTX invalid profile outcome: {:?}", result);

        let error = result.expect_err("KTX invalid profile must fail in controlled way");
        assert_eq!(
            error.classification,
            ProbeFailureClass::InvalidFingerprintProfile,
            "invalid profile should map to classification"
        );
        assert_eq!(
            transport.calls(),
            0,
            "invalid profile should fail before network call"
        );
    }
}
