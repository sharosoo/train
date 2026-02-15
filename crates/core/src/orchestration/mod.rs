pub mod adapters;
pub mod command_bridge;
pub mod retry;
pub mod state_machine;

#[cfg(test)]
mod tests {
    use super::adapters::{KtxAdapter, ProviderAdapter, SrtAdapter};
    use super::retry::{run_with_retry, DeterministicBackoff, RetryDirective};
    use super::state_machine::{available_actions, ReservationAction, ReservationSnapshot};
    use crate::providers::ktx::{KtxError, KtxErrorKind};
    use crate::providers::srt::SrtProviderError;

    fn assert_actions(
        adapter: &dyn ProviderAdapter,
        snapshot: ReservationSnapshot,
        expected: &[ReservationAction],
    ) {
        let state = adapter.resolve_state(snapshot);
        let actions = available_actions(state);
        assert_eq!(actions.as_slice(), expected);
    }

    #[test]
    fn reservation_unpaid_can_pay() {
        let srt = SrtAdapter;
        let ktx = KtxAdapter;
        let snapshot = ReservationSnapshot {
            is_waiting: false,
            is_paid: false,
            is_ticket: false,
        };

        assert_actions(
            &srt,
            snapshot,
            &[ReservationAction::Pay, ReservationAction::Cancel],
        );
        assert_actions(
            &ktx,
            snapshot,
            &[ReservationAction::Pay, ReservationAction::Cancel],
        );
    }

    #[test]
    fn reservation_waiting_cannot_pay() {
        let adapters: [&dyn ProviderAdapter; 2] = [&SrtAdapter, &KtxAdapter];
        for adapter in adapters {
            let state = adapter.resolve_state(ReservationSnapshot {
                is_waiting: true,
                is_paid: false,
                is_ticket: false,
            });
            let actions = available_actions(state);
            assert_eq!(actions, vec![ReservationAction::Cancel]);
        }
    }

    #[test]
    fn reservation_paid_or_issued_ticket_refunds() {
        let adapters: [&dyn ProviderAdapter; 2] = [&SrtAdapter, &KtxAdapter];
        for adapter in adapters {
            let paid_actions = available_actions(adapter.resolve_state(ReservationSnapshot {
                is_waiting: false,
                is_paid: true,
                is_ticket: false,
            }));
            assert_eq!(paid_actions, vec![ReservationAction::Refund]);

            let issued_ticket_actions =
                available_actions(adapter.resolve_state(ReservationSnapshot {
                    is_waiting: false,
                    is_paid: false,
                    is_ticket: true,
                }));
            assert_eq!(issued_ticket_actions, vec![ReservationAction::Refund]);
        }
    }

    #[test]
    fn retry_recovers_from_transient_error() {
        let adapter = SrtAdapter;
        let backoff = DeterministicBackoff::new(vec![11, 17, 23], 23);
        let mut attempts = 0_usize;
        let mut observed_delays = Vec::new();

        let result = run_with_retry(
            || {
                attempts += 1;
                if attempts == 1 {
                    Err(adapter.classify_srt_error(&SrtProviderError::Transport(
                        "사용자가 많아 접속이 원활하지 않습니다".to_string(),
                    )))
                } else {
                    Ok("reserved")
                }
            },
            &backoff,
            3,
            |delay| observed_delays.push(delay),
        );

        assert_eq!(result.expect("retry should recover"), "reserved");
        assert_eq!(attempts, 2);
        assert_eq!(observed_delays, vec![11]);
    }

    #[test]
    fn retry_stops_on_non_recoverable_error() {
        let adapter = KtxAdapter;
        let backoff = DeterministicBackoff::new(vec![5, 7], 7);
        let mut attempts = 0_usize;

        let result: Result<(), RetryDirective> = run_with_retry(
            || {
                attempts += 1;
                let error = KtxError {
                    kind: KtxErrorKind::Korail,
                    code: Some("ETC".to_string()),
                    message: "hard failure".to_string(),
                };
                Err(adapter.classify_ktx_error(&error))
            },
            &backoff,
            4,
            |_| {},
        );

        assert_eq!(attempts, 1);
        assert_eq!(result, Err(RetryDirective::Abort));
    }

    #[test]
    fn srt_error_matrix_classifies_recoverable_branches() {
        let adapter = SrtAdapter;

        assert_eq!(
            adapter.classify_srt_error(&SrtProviderError::Transport(
                "로그인 후 사용하십시오".to_string(),
            )),
            RetryDirective::Reauthenticate
        );
        assert_eq!(
            adapter.classify_srt_error(&SrtProviderError::Transport(
                "정상적인 경로로 접근 부탁드립니다".to_string(),
            )),
            RetryDirective::ClearSession
        );
        assert_eq!(
            adapter.classify_srt_error(&SrtProviderError::InvalidStation {
                departure: "수서".to_string(),
                arrival: "부산".to_string(),
            }),
            RetryDirective::Abort
        );
    }

    #[test]
    fn ktx_error_matrix_classifies_recoverable_branches() {
        let adapter = KtxAdapter;

        let login_error = KtxError {
            kind: KtxErrorKind::NeedToLogin,
            code: Some("P058".to_string()),
            message: "Need to Login".to_string(),
        };
        let sold_out_error = KtxError {
            kind: KtxErrorKind::SoldOut,
            code: Some("ERR211161".to_string()),
            message: "Sold out".to_string(),
        };

        assert_eq!(
            adapter.classify_ktx_error(&login_error),
            RetryDirective::Reauthenticate
        );
        assert_eq!(
            adapter.classify_ktx_error(&sold_out_error),
            RetryDirective::Retry
        );
    }
}
