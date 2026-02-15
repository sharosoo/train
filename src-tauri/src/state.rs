use app_core::orchestration::command_bridge::{
    available_actions_for, CommandBridgeService, KtxLoginSnapshot, ProviderLoginSnapshot,
    ReservationRecord, SrtLoginSnapshot,
};
use app_core::orchestration::state_machine::ReservationAction;
use app_core::storage::schema::RailProvider;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Provider {
    Srt,
    Ktx,
}

impl From<RailProvider> for Provider {
    fn from(value: RailProvider) -> Self {
        match value {
            RailProvider::Srt => Self::Srt,
            RailProvider::Ktx => Self::Ktx,
        }
    }
}

impl From<Provider> for RailProvider {
    fn from(value: Provider) -> Self {
        match value {
            Provider::Srt => Self::Srt,
            Provider::Ktx => Self::Ktx,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    pub provider: Provider,
    pub is_logged_in: bool,
    pub membership_number: Option<String>,
    pub display_name: Option<String>,
    pub phone_number: Option<String>,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            provider: Provider::Srt,
            is_logged_in: false,
            membership_number: None,
            display_name: None,
            phone_number: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProgressState {
    #[default]
    Idle,
    InFlight,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchProgressState {
    pub state: ProgressState,
    pub last_request_id: Option<String>,
    pub result_count: usize,
    pub last_error_code: Option<String>,
}

impl Default for SearchProgressState {
    fn default() -> Self {
        Self {
            state: ProgressState::Idle,
            last_request_id: None,
            result_count: 0,
            last_error_code: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReservationActionView {
    Pay,
    Cancel,
    Refund,
}

impl From<ReservationAction> for ReservationActionView {
    fn from(value: ReservationAction) -> Self {
        match value {
            ReservationAction::Pay => Self::Pay,
            ReservationAction::Cancel => Self::Cancel,
            ReservationAction::Refund => Self::Refund,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReservationProgressState {
    pub state: ProgressState,
    pub active_reservation_id: Option<String>,
    pub available_actions: Vec<ReservationActionView>,
    pub last_error_code: Option<String>,
}

impl Default for ReservationProgressState {
    fn default() -> Self {
        Self {
            state: ProgressState::Idle,
            active_reservation_id: None,
            available_actions: Vec::new(),
            last_error_code: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandStateSnapshot {
    pub session: SessionState,
    pub search: SearchProgressState,
    pub reservation: ReservationProgressState,
}

pub struct AppCommandState {
    pub service: Arc<dyn CommandBridgeService>,
    session: Mutex<SessionState>,
    search: Mutex<SearchProgressState>,
    reservation: Mutex<ReservationProgressState>,
}

impl AppCommandState {
    pub fn new(service: Arc<dyn CommandBridgeService>) -> Self {
        Self {
            service,
            session: Mutex::new(SessionState::default()),
            search: Mutex::new(SearchProgressState::default()),
            reservation: Mutex::new(ReservationProgressState::default()),
        }
    }

    pub fn snapshot(&self) -> CommandStateSnapshot {
        CommandStateSnapshot {
            session: self.session.lock().expect("session lock poisoned").clone(),
            search: self.search.lock().expect("search lock poisoned").clone(),
            reservation: self
                .reservation
                .lock()
                .expect("reservation lock poisoned")
                .clone(),
        }
    }

    pub fn normalize_login_state(&self, raw: ProviderLoginSnapshot) -> SessionState {
        let normalized = normalize_login_state(raw);
        *self.session.lock().expect("session lock poisoned") = normalized.clone();
        normalized
    }

    pub fn mark_search_in_flight(&self) {
        let mut search = self.search.lock().expect("search lock poisoned");
        search.state = ProgressState::InFlight;
        search.last_error_code = None;
    }

    pub fn mark_search_success(&self, request_id: String, result_count: usize) {
        let mut search = self.search.lock().expect("search lock poisoned");
        search.state = ProgressState::Succeeded;
        search.last_request_id = Some(request_id);
        search.result_count = result_count;
        search.last_error_code = None;
    }

    pub fn mark_search_error(&self, error_code: String) {
        let mut search = self.search.lock().expect("search lock poisoned");
        search.state = ProgressState::Failed;
        search.last_error_code = Some(error_code);
    }

    pub fn mark_reservation_in_flight(&self) {
        let mut reservation = self.reservation.lock().expect("reservation lock poisoned");
        reservation.state = ProgressState::InFlight;
        reservation.last_error_code = None;
    }

    pub fn mark_reservation_success(&self, record: &ReservationRecord) {
        let actions = available_actions_for(record.provider, record.status)
            .into_iter()
            .map(ReservationActionView::from)
            .collect::<Vec<_>>();

        let mut reservation = self.reservation.lock().expect("reservation lock poisoned");
        reservation.state = ProgressState::Succeeded;
        reservation.active_reservation_id = Some(record.reservation_id.clone());
        reservation.available_actions = actions;
        reservation.last_error_code = None;
    }

    pub fn mark_reservation_error(&self, error_code: String) {
        let mut reservation = self.reservation.lock().expect("reservation lock poisoned");
        reservation.state = ProgressState::Failed;
        reservation.last_error_code = Some(error_code);
    }
}

pub fn normalize_login_state(raw: ProviderLoginSnapshot) -> SessionState {
    match raw {
        ProviderLoginSnapshot::Srt(SrtLoginSnapshot {
            is_login,
            membership_number,
            membership_name,
            phone_number,
        }) => SessionState {
            provider: Provider::Srt,
            is_logged_in: is_login,
            membership_number,
            display_name: membership_name,
            phone_number,
        },
        ProviderLoginSnapshot::Ktx(KtxLoginSnapshot {
            logined,
            membership_number,
            name,
            phone_number,
        }) => SessionState {
            provider: Provider::Ktx,
            is_logged_in: logined,
            membership_number,
            display_name: name,
            phone_number,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_core::orchestration::command_bridge::{
        CancelRequest, CommandBridgeError, PayRequest, RefundRequest, ReserveRequest,
        SearchRequest, SearchResult,
    };

    struct NoopService;

    impl CommandBridgeService for NoopService {
        fn session_snapshot(
            &self,
            provider: RailProvider,
        ) -> Result<ProviderLoginSnapshot, CommandBridgeError> {
            let snapshot = match provider {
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
            Ok(snapshot)
        }

        fn search(&self, _request: SearchRequest) -> Result<SearchResult, CommandBridgeError> {
            Err(CommandBridgeError::new(
                app_core::orchestration::command_bridge::CommandBridgeErrorKind::Internal,
                "noop",
                "noop",
                false,
            ))
        }

        fn reserve(
            &self,
            _request: ReserveRequest,
        ) -> Result<ReservationRecord, CommandBridgeError> {
            Err(CommandBridgeError::new(
                app_core::orchestration::command_bridge::CommandBridgeErrorKind::Internal,
                "noop",
                "noop",
                false,
            ))
        }

        fn pay(&self, _request: PayRequest) -> Result<ReservationRecord, CommandBridgeError> {
            Err(CommandBridgeError::new(
                app_core::orchestration::command_bridge::CommandBridgeErrorKind::Internal,
                "noop",
                "noop",
                false,
            ))
        }

        fn cancel(&self, _request: CancelRequest) -> Result<ReservationRecord, CommandBridgeError> {
            Err(CommandBridgeError::new(
                app_core::orchestration::command_bridge::CommandBridgeErrorKind::Internal,
                "noop",
                "noop",
                false,
            ))
        }

        fn refund(&self, _request: RefundRequest) -> Result<ReservationRecord, CommandBridgeError> {
            Err(CommandBridgeError::new(
                app_core::orchestration::command_bridge::CommandBridgeErrorKind::Internal,
                "noop",
                "noop",
                false,
            ))
        }
    }

    #[test]
    fn normalize_login_state_maps_srt_is_login() {
        let normalized = normalize_login_state(ProviderLoginSnapshot::Srt(SrtLoginSnapshot {
            is_login: true,
            membership_number: Some("SRT-123".to_string()),
            membership_name: Some("SRT User".to_string()),
            phone_number: Some("010-1111-1111".to_string()),
        }));

        assert_eq!(normalized.provider, Provider::Srt);
        assert!(normalized.is_logged_in);
        assert_eq!(normalized.display_name.as_deref(), Some("SRT User"));
    }

    #[test]
    fn normalize_login_state_maps_ktx_logined() {
        let normalized = normalize_login_state(ProviderLoginSnapshot::Ktx(KtxLoginSnapshot {
            logined: true,
            membership_number: Some("KTX-123".to_string()),
            name: Some("KTX User".to_string()),
            phone_number: Some("010-2222-2222".to_string()),
        }));

        assert_eq!(normalized.provider, Provider::Ktx);
        assert!(normalized.is_logged_in);
        assert_eq!(normalized.display_name.as_deref(), Some("KTX User"));
    }

    #[test]
    fn mark_reservation_success_uses_core_available_actions() {
        let state = AppCommandState::new(Arc::new(NoopService));
        let record = ReservationRecord {
            provider: RailProvider::Srt,
            reservation_id: "RSV-900".to_string(),
            status: app_core::orchestration::state_machine::ReservationSnapshot::unpaid(),
            details: "created".to_string(),
        };

        state.mark_reservation_success(&record);

        let snapshot = state.snapshot();
        assert_eq!(snapshot.reservation.available_actions.len(), 2);
        assert_eq!(
            snapshot.reservation.available_actions[0],
            ReservationActionView::Pay
        );
        assert_eq!(
            snapshot.reservation.available_actions[1],
            ReservationActionView::Cancel
        );
    }
}
