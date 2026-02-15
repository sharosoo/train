use crate::state::{AppCommandState, CommandStateSnapshot, Provider, ReservationActionView};
use app_core::orchestration::command_bridge::{
    CancelRequest, CommandBridgeError, CommandBridgeErrorKind, PayRequest, RefundRequest,
    ReservationRecord, ReserveRequest, SearchRequest, SearchResult,
};
use app_core::orchestration::state_machine::{derive_state, ReservationSnapshot, ReservationState};
use app_core::storage::schema::RailProvider;
use serde::{Deserialize, Serialize};

pub type CommandResult<T> = Result<CommandEnvelope<T>, UiCommandError>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandEnvelope<T> {
    pub success: bool,
    pub payload: T,
    pub state: CommandStateSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiCommandErrorKind {
    Unauthorized,
    InvalidInput,
    NotFound,
    Conflict,
    Provider,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiCommandError {
    pub kind: UiCommandErrorKind,
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl From<CommandBridgeError> for UiCommandError {
    fn from(value: CommandBridgeError) -> Self {
        let kind = match value.kind {
            CommandBridgeErrorKind::Unauthorized => UiCommandErrorKind::Unauthorized,
            CommandBridgeErrorKind::InvalidInput => UiCommandErrorKind::InvalidInput,
            CommandBridgeErrorKind::NotFound => UiCommandErrorKind::NotFound,
            CommandBridgeErrorKind::Conflict => UiCommandErrorKind::Conflict,
            CommandBridgeErrorKind::Provider => UiCommandErrorKind::Provider,
            CommandBridgeErrorKind::Internal => UiCommandErrorKind::Internal,
        };

        Self {
            kind,
            code: value.code,
            message: value.message,
            retryable: value.retryable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchCommandRequest {
    pub provider: Provider,
    pub departure: String,
    pub arrival: String,
    pub date: String,
    pub time: String,
    pub passenger_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainPayload {
    pub train_id: String,
    pub train_name: String,
    pub departure_time: String,
    pub arrival_time: String,
    pub has_seat: bool,
    pub has_waiting_list: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchCommandPayload {
    pub request_id: String,
    pub trains: Vec<TrainPayload>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReserveCommandRequest {
    pub provider: Provider,
    pub train_id: String,
    pub passenger_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReservationActionCommandRequest {
    pub provider: Provider,
    pub reservation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayCommandRequest {
    pub provider: Provider,
    pub reservation_id: String,
    pub card_reference: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReservationCommandPayload {
    pub reservation_id: String,
    pub details: String,
    pub status: ReservationStatusView,
    pub available_actions: Vec<ReservationActionView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReservationStatusView {
    Unpaid,
    Paid,
    Waiting,
    Ticket,
}

#[tauri::command]
pub fn search(
    state: tauri::State<'_, AppCommandState>,
    request: SearchCommandRequest,
) -> CommandResult<SearchCommandPayload> {
    handle_search(state.inner(), request)
}

#[tauri::command]
pub fn reserve(
    state: tauri::State<'_, AppCommandState>,
    request: ReserveCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    handle_reserve(state.inner(), request)
}

#[tauri::command]
pub fn pay(
    state: tauri::State<'_, AppCommandState>,
    request: PayCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    handle_pay(state.inner(), request)
}

#[tauri::command]
pub fn cancel(
    state: tauri::State<'_, AppCommandState>,
    request: ReservationActionCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    handle_cancel(state.inner(), request)
}

#[tauri::command]
pub fn refund(
    state: tauri::State<'_, AppCommandState>,
    request: ReservationActionCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    handle_refund(state.inner(), request)
}

pub fn handle_search(
    state: &AppCommandState,
    request: SearchCommandRequest,
) -> CommandResult<SearchCommandPayload> {
    let provider = rail_provider(request.provider);
    state.mark_search_in_flight();
    refresh_session_state(state, provider).inspect_err(|error| {
        state.mark_search_error(error.code.clone());
    })?;

    let result = state
        .service
        .search(to_search_request(request))
        .map_err(|error| {
            let mapped = UiCommandError::from(error);
            state.mark_search_error(mapped.code.clone());
            mapped
        })?;

    state.mark_search_success(result.request_id.clone(), result.trains.len());

    Ok(CommandEnvelope {
        success: true,
        payload: to_search_payload(result),
        state: state.snapshot(),
    })
}

pub fn handle_reserve(
    state: &AppCommandState,
    request: ReserveCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    let provider = rail_provider(request.provider);
    state.mark_reservation_in_flight();
    refresh_session_state(state, provider).inspect_err(|error| {
        state.mark_reservation_error(error.code.clone());
    })?;

    let record = state
        .service
        .reserve(to_reserve_request(request))
        .map_err(|error| {
            let mapped = UiCommandError::from(error);
            state.mark_reservation_error(mapped.code.clone());
            mapped
        })?;

    state.mark_reservation_success(&record);

    Ok(CommandEnvelope {
        success: true,
        payload: to_reservation_payload(&record, state),
        state: state.snapshot(),
    })
}

pub fn handle_pay(
    state: &AppCommandState,
    request: PayCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    let provider = rail_provider(request.provider);
    state.mark_reservation_in_flight();
    refresh_session_state(state, provider).inspect_err(|error| {
        state.mark_reservation_error(error.code.clone());
    })?;

    let record = state
        .service
        .pay(to_pay_request(request))
        .map_err(|error| {
            let mapped = UiCommandError::from(error);
            state.mark_reservation_error(mapped.code.clone());
            mapped
        })?;

    state.mark_reservation_success(&record);

    Ok(CommandEnvelope {
        success: true,
        payload: to_reservation_payload(&record, state),
        state: state.snapshot(),
    })
}

pub fn handle_cancel(
    state: &AppCommandState,
    request: ReservationActionCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    let provider = rail_provider(request.provider);
    state.mark_reservation_in_flight();
    refresh_session_state(state, provider).inspect_err(|error| {
        state.mark_reservation_error(error.code.clone());
    })?;

    let record = state
        .service
        .cancel(to_cancel_request(request))
        .map_err(|error| {
            let mapped = UiCommandError::from(error);
            state.mark_reservation_error(mapped.code.clone());
            mapped
        })?;

    state.mark_reservation_success(&record);

    Ok(CommandEnvelope {
        success: true,
        payload: to_reservation_payload(&record, state),
        state: state.snapshot(),
    })
}

pub fn handle_refund(
    state: &AppCommandState,
    request: ReservationActionCommandRequest,
) -> CommandResult<ReservationCommandPayload> {
    let provider = rail_provider(request.provider);
    state.mark_reservation_in_flight();
    refresh_session_state(state, provider).inspect_err(|error| {
        state.mark_reservation_error(error.code.clone());
    })?;

    let record = state
        .service
        .refund(to_refund_request(request))
        .map_err(|error| {
            let mapped = UiCommandError::from(error);
            state.mark_reservation_error(mapped.code.clone());
            mapped
        })?;

    state.mark_reservation_success(&record);

    Ok(CommandEnvelope {
        success: true,
        payload: to_reservation_payload(&record, state),
        state: state.snapshot(),
    })
}

fn refresh_session_state(
    state: &AppCommandState,
    provider: RailProvider,
) -> Result<(), UiCommandError> {
    let raw = state
        .service
        .session_snapshot(provider)
        .map_err(UiCommandError::from)?;
    state.normalize_login_state(raw);
    Ok(())
}

fn rail_provider(provider: Provider) -> RailProvider {
    provider.into()
}

fn to_search_request(request: SearchCommandRequest) -> SearchRequest {
    SearchRequest {
        provider: rail_provider(request.provider),
        departure: request.departure,
        arrival: request.arrival,
        date: request.date,
        time: request.time,
        passenger_count: request.passenger_count,
    }
}

fn to_reserve_request(request: ReserveCommandRequest) -> ReserveRequest {
    ReserveRequest {
        provider: rail_provider(request.provider),
        train_id: request.train_id,
        passenger_count: request.passenger_count,
    }
}

fn to_pay_request(request: PayCommandRequest) -> PayRequest {
    PayRequest {
        provider: rail_provider(request.provider),
        reservation_id: request.reservation_id,
        card_reference: request.card_reference,
    }
}

fn to_cancel_request(request: ReservationActionCommandRequest) -> CancelRequest {
    CancelRequest {
        provider: rail_provider(request.provider),
        reservation_id: request.reservation_id,
    }
}

fn to_refund_request(request: ReservationActionCommandRequest) -> RefundRequest {
    RefundRequest {
        provider: rail_provider(request.provider),
        reservation_id: request.reservation_id,
    }
}

fn to_search_payload(result: SearchResult) -> SearchCommandPayload {
    SearchCommandPayload {
        request_id: result.request_id,
        trains: result
            .trains
            .into_iter()
            .map(|train| TrainPayload {
                train_id: train.train_id,
                train_name: train.train_name,
                departure_time: train.departure_time,
                arrival_time: train.arrival_time,
                has_seat: train.has_seat,
                has_waiting_list: train.has_waiting_list,
            })
            .collect(),
    }
}

fn to_reservation_payload(
    record: &ReservationRecord,
    state: &AppCommandState,
) -> ReservationCommandPayload {
    let snapshot = state.snapshot();
    ReservationCommandPayload {
        reservation_id: record.reservation_id.clone(),
        details: record.details.clone(),
        status: to_reservation_status(record.status),
        available_actions: snapshot.reservation.available_actions,
    }
}

fn to_reservation_status(snapshot: ReservationSnapshot) -> ReservationStatusView {
    match derive_state(snapshot) {
        ReservationState::Unpaid => ReservationStatusView::Unpaid,
        ReservationState::Paid => ReservationStatusView::Paid,
        ReservationState::Waiting => ReservationStatusView::Waiting,
        ReservationState::IssuedTicket => ReservationStatusView::Ticket,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_core::orchestration::command_bridge::{
        CommandBridgeService, KtxLoginSnapshot, ProviderLoginSnapshot, SrtLoginSnapshot,
        TrainSummary,
    };
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    struct MockCommandBridgeService {
        sessions: Mutex<VecDeque<ProviderLoginSnapshot>>,
        search_results: Mutex<VecDeque<Result<SearchResult, CommandBridgeError>>>,
        reserve_results: Mutex<VecDeque<Result<ReservationRecord, CommandBridgeError>>>,
        pay_results: Mutex<VecDeque<Result<ReservationRecord, CommandBridgeError>>>,
        cancel_results: Mutex<VecDeque<Result<ReservationRecord, CommandBridgeError>>>,
        refund_results: Mutex<VecDeque<Result<ReservationRecord, CommandBridgeError>>>,
    }

    impl MockCommandBridgeService {
        fn new() -> Self {
            Self {
                sessions: Mutex::new(VecDeque::from(vec![ProviderLoginSnapshot::Srt(
                    SrtLoginSnapshot {
                        is_login: true,
                        membership_number: Some("SRT-001".to_string()),
                        membership_name: Some("SRT Tester".to_string()),
                        phone_number: Some("010-0000-0001".to_string()),
                    },
                )])),
                search_results: Mutex::new(VecDeque::from(vec![Ok(SearchResult {
                    request_id: "search-001".to_string(),
                    trains: vec![TrainSummary {
                        train_id: "SRT-101".to_string(),
                        train_name: "SRT".to_string(),
                        departure_time: "120000".to_string(),
                        arrival_time: "140000".to_string(),
                        has_seat: true,
                        has_waiting_list: false,
                    }],
                })])),
                reserve_results: Mutex::new(VecDeque::from(vec![Ok(ReservationRecord {
                    provider: RailProvider::Srt,
                    reservation_id: "RSV-001".to_string(),
                    status: ReservationSnapshot::unpaid(),
                    details: "reservation created".to_string(),
                })])),
                pay_results: Mutex::new(VecDeque::from(vec![Ok(ReservationRecord {
                    provider: RailProvider::Srt,
                    reservation_id: "RSV-001".to_string(),
                    status: ReservationSnapshot::paid(),
                    details: "payment completed".to_string(),
                })])),
                cancel_results: Mutex::new(VecDeque::from(vec![Ok(ReservationRecord {
                    provider: RailProvider::Srt,
                    reservation_id: "RSV-001".to_string(),
                    status: ReservationSnapshot::waiting(),
                    details: "reservation cancelled".to_string(),
                })])),
                refund_results: Mutex::new(VecDeque::from(vec![Ok(ReservationRecord {
                    provider: RailProvider::Ktx,
                    reservation_id: "RSV-002".to_string(),
                    status: ReservationSnapshot::issued_ticket(),
                    details: "refund completed".to_string(),
                })])),
            }
        }

        fn with_reserve_error(error: CommandBridgeError) -> Self {
            let mut service = Self::new();
            service.reserve_results = Mutex::new(VecDeque::from(vec![Err(error)]));
            service
        }

        fn next_or_default<T>(queue: &Mutex<VecDeque<T>>, default: T) -> T {
            queue
                .lock()
                .expect("queue lock poisoned")
                .pop_front()
                .unwrap_or(default)
        }
    }

    impl CommandBridgeService for MockCommandBridgeService {
        fn session_snapshot(
            &self,
            provider: RailProvider,
        ) -> Result<ProviderLoginSnapshot, CommandBridgeError> {
            let fallback = match provider {
                RailProvider::Srt => ProviderLoginSnapshot::Srt(SrtLoginSnapshot {
                    is_login: false,
                    membership_number: None,
                    membership_name: None,
                    phone_number: None,
                }),
                RailProvider::Ktx => ProviderLoginSnapshot::Ktx(KtxLoginSnapshot {
                    logined: false,
                    membership_number: None,
                    name: None,
                    phone_number: None,
                }),
            };

            Ok(Self::next_or_default(&self.sessions, fallback))
        }

        fn search(&self, _request: SearchRequest) -> Result<SearchResult, CommandBridgeError> {
            Self::next_or_default(
                &self.search_results,
                Err(CommandBridgeError::new(
                    CommandBridgeErrorKind::Internal,
                    "search.queue.empty",
                    "search queue empty",
                    false,
                )),
            )
        }

        fn reserve(
            &self,
            _request: ReserveRequest,
        ) -> Result<ReservationRecord, CommandBridgeError> {
            Self::next_or_default(
                &self.reserve_results,
                Err(CommandBridgeError::new(
                    CommandBridgeErrorKind::Internal,
                    "reserve.queue.empty",
                    "reserve queue empty",
                    false,
                )),
            )
        }

        fn pay(&self, _request: PayRequest) -> Result<ReservationRecord, CommandBridgeError> {
            Self::next_or_default(
                &self.pay_results,
                Err(CommandBridgeError::new(
                    CommandBridgeErrorKind::Internal,
                    "pay.queue.empty",
                    "pay queue empty",
                    false,
                )),
            )
        }

        fn cancel(&self, _request: CancelRequest) -> Result<ReservationRecord, CommandBridgeError> {
            Self::next_or_default(
                &self.cancel_results,
                Err(CommandBridgeError::new(
                    CommandBridgeErrorKind::Internal,
                    "cancel.queue.empty",
                    "cancel queue empty",
                    false,
                )),
            )
        }

        fn refund(&self, _request: RefundRequest) -> Result<ReservationRecord, CommandBridgeError> {
            Self::next_or_default(
                &self.refund_results,
                Err(CommandBridgeError::new(
                    CommandBridgeErrorKind::Internal,
                    "refund.queue.empty",
                    "refund queue empty",
                    false,
                )),
            )
        }
    }

    fn build_state(service: MockCommandBridgeService) -> AppCommandState {
        AppCommandState::new(Arc::new(service))
    }

    #[test]
    fn command_search_contract() {
        let state = build_state(MockCommandBridgeService::new());
        let result = handle_search(
            &state,
            SearchCommandRequest {
                provider: Provider::Srt,
                departure: "수서".to_string(),
                arrival: "부산".to_string(),
                date: "20260101".to_string(),
                time: "120000".to_string(),
                passenger_count: 1,
            },
        )
        .expect("search command should succeed");

        assert!(result.success);
        assert_eq!(result.payload.request_id, "search-001");
        assert_eq!(result.payload.trains.len(), 1);
    }

    #[test]
    fn command_reserve_flow() {
        let state = build_state(MockCommandBridgeService::new());
        let result = handle_reserve(
            &state,
            ReserveCommandRequest {
                provider: Provider::Srt,
                train_id: "SRT-101".to_string(),
                passenger_count: 1,
            },
        )
        .expect("reserve command should succeed");

        assert!(result.success);
        assert_eq!(result.payload.reservation_id, "RSV-001");
        assert_eq!(result.payload.status, ReservationStatusView::Unpaid);
        assert_eq!(result.payload.available_actions.len(), 2);
    }

    #[test]
    fn command_pay_contract() {
        let state = build_state(MockCommandBridgeService::new());
        let result = handle_pay(
            &state,
            PayCommandRequest {
                provider: Provider::Srt,
                reservation_id: "RSV-001".to_string(),
                card_reference: "card:default".to_string(),
            },
        )
        .expect("pay command should succeed");

        assert!(result.success);
        assert_eq!(result.payload.status, ReservationStatusView::Paid);
        assert_eq!(
            result.payload.available_actions,
            vec![ReservationActionView::Refund]
        );
    }

    #[test]
    fn command_cancel_contract() {
        let state = build_state(MockCommandBridgeService::new());
        let result = handle_cancel(
            &state,
            ReservationActionCommandRequest {
                provider: Provider::Srt,
                reservation_id: "RSV-001".to_string(),
            },
        )
        .expect("cancel command should succeed");

        assert!(result.success);
        assert_eq!(result.payload.reservation_id, "RSV-001");
        assert_eq!(result.payload.status, ReservationStatusView::Waiting);
    }

    #[test]
    fn command_refund_contract() {
        let state = build_state(MockCommandBridgeService::new());
        let result = handle_refund(
            &state,
            ReservationActionCommandRequest {
                provider: Provider::Ktx,
                reservation_id: "RSV-002".to_string(),
            },
        )
        .expect("refund command should succeed");

        assert!(result.success);
        assert_eq!(result.payload.status, ReservationStatusView::Ticket);
        assert_eq!(
            result.payload.available_actions,
            vec![ReservationActionView::Refund]
        );
    }

    #[test]
    fn command_error_mapping_is_stable_and_typed() {
        let service = MockCommandBridgeService::with_reserve_error(CommandBridgeError::new(
            CommandBridgeErrorKind::Unauthorized,
            "session.expired",
            "login required",
            true,
        ));
        let state = build_state(service);

        let error = handle_reserve(
            &state,
            ReserveCommandRequest {
                provider: Provider::Srt,
                train_id: "SRT-101".to_string(),
                passenger_count: 1,
            },
        )
        .expect_err("reserve command should map errors");

        assert_eq!(error.kind, UiCommandErrorKind::Unauthorized);
        assert_eq!(error.code, "session.expired");
        assert!(error.retryable);

        let serialized = serde_json::to_value(&error).expect("error should serialize");
        assert_eq!(serialized["kind"], "unauthorized");
        assert_eq!(serialized["code"], "session.expired");
        assert_eq!(serialized["message"], "login required");
        assert_eq!(serialized["retryable"], true);
    }
}
