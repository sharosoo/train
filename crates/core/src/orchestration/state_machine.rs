#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservationSnapshot {
    pub is_waiting: bool,
    pub is_paid: bool,
    pub is_ticket: bool,
}

impl ReservationSnapshot {
    pub fn unpaid() -> Self {
        Self {
            is_waiting: false,
            is_paid: false,
            is_ticket: false,
        }
    }

    pub fn waiting() -> Self {
        Self {
            is_waiting: true,
            is_paid: false,
            is_ticket: false,
        }
    }

    pub fn paid() -> Self {
        Self {
            is_waiting: false,
            is_paid: true,
            is_ticket: false,
        }
    }

    pub fn issued_ticket() -> Self {
        Self {
            is_waiting: false,
            is_paid: false,
            is_ticket: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationState {
    Unpaid,
    Paid,
    Waiting,
    IssuedTicket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationAction {
    Pay,
    Cancel,
    Refund,
}

pub fn derive_state(snapshot: ReservationSnapshot) -> ReservationState {
    if snapshot.is_ticket {
        return ReservationState::IssuedTicket;
    }

    if snapshot.is_paid {
        return ReservationState::Paid;
    }

    if snapshot.is_waiting {
        return ReservationState::Waiting;
    }

    ReservationState::Unpaid
}

pub fn available_actions(state: ReservationState) -> Vec<ReservationAction> {
    match state {
        ReservationState::Unpaid => vec![ReservationAction::Pay, ReservationAction::Cancel],
        ReservationState::Waiting => vec![ReservationAction::Cancel],
        ReservationState::Paid | ReservationState::IssuedTicket => {
            vec![ReservationAction::Refund]
        }
    }
}
