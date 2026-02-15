use super::adapters::{KtxAdapter, ProviderAdapter, SrtAdapter};
use super::state_machine::{available_actions, ReservationAction, ReservationSnapshot};
use crate::storage::schema::RailProvider;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchRequest {
    pub provider: RailProvider,
    pub departure: String,
    pub arrival: String,
    pub date: String,
    pub time: String,
    pub passenger_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainSummary {
    pub train_id: String,
    pub train_name: String,
    pub departure_time: String,
    pub arrival_time: String,
    pub has_seat: bool,
    pub has_waiting_list: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub request_id: String,
    pub trains: Vec<TrainSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReserveRequest {
    pub provider: RailProvider,
    pub train_id: String,
    pub passenger_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayRequest {
    pub provider: RailProvider,
    pub reservation_id: String,
    pub card_reference: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelRequest {
    pub provider: RailProvider,
    pub reservation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundRequest {
    pub provider: RailProvider,
    pub reservation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationRecord {
    pub provider: RailProvider,
    pub reservation_id: String,
    pub status: ReservationSnapshot,
    pub details: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrtLoginSnapshot {
    pub is_login: bool,
    pub membership_number: Option<String>,
    pub membership_name: Option<String>,
    pub phone_number: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxLoginSnapshot {
    pub logined: bool,
    pub membership_number: Option<String>,
    pub name: Option<String>,
    pub phone_number: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderLoginSnapshot {
    Srt(SrtLoginSnapshot),
    Ktx(KtxLoginSnapshot),
}

impl ProviderLoginSnapshot {
    pub fn provider(&self) -> RailProvider {
        match self {
            Self::Srt(_) => RailProvider::Srt,
            Self::Ktx(_) => RailProvider::Ktx,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandBridgeErrorKind {
    Unauthorized,
    InvalidInput,
    NotFound,
    Conflict,
    Provider,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandBridgeError {
    pub kind: CommandBridgeErrorKind,
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl CommandBridgeError {
    pub fn new(
        kind: CommandBridgeErrorKind,
        code: impl Into<String>,
        message: impl Into<String>,
        retryable: bool,
    ) -> Self {
        Self {
            kind,
            code: code.into(),
            message: message.into(),
            retryable,
        }
    }
}

pub trait CommandBridgeService: Send + Sync {
    fn session_snapshot(
        &self,
        provider: RailProvider,
    ) -> Result<ProviderLoginSnapshot, CommandBridgeError>;

    fn search(&self, request: SearchRequest) -> Result<SearchResult, CommandBridgeError>;

    fn reserve(&self, request: ReserveRequest) -> Result<ReservationRecord, CommandBridgeError>;

    fn pay(&self, request: PayRequest) -> Result<ReservationRecord, CommandBridgeError>;

    fn cancel(&self, request: CancelRequest) -> Result<ReservationRecord, CommandBridgeError>;

    fn refund(&self, request: RefundRequest) -> Result<ReservationRecord, CommandBridgeError>;
}

pub fn available_actions_for(
    provider: RailProvider,
    snapshot: ReservationSnapshot,
) -> Vec<ReservationAction> {
    let state = match provider {
        RailProvider::Srt => SrtAdapter.resolve_state(snapshot),
        RailProvider::Ktx => KtxAdapter.resolve_state(snapshot),
    };

    available_actions(state)
}
