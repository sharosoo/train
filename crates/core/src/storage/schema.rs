use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailProvider {
    Srt,
    Ktx,
}

impl RailProvider {
    pub fn canonical_slug(self) -> &'static str {
        match self {
            Self::Srt => "srt",
            Self::Ktx => "ktx",
        }
    }

    pub fn legacy_namespace(self) -> &'static str {
        match self {
            Self::Srt => "SRT",
            Self::Ktx => "KTX",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct LoginCredentials {
    pub user_id: String,
    pub password: String,
    pub login_ok: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct CardSettings {
    pub number: String,
    pub password: String,
    pub birthday: String,
    pub expire: String,
    pub card_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationSettings {
    pub stations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReservationOption {
    Child,
    Senior,
    Disability1To3,
    Disability4To6,
    KtxOnly,
    Unknown(String),
}

impl ReservationOption {
    pub fn from_legacy_token(value: &str) -> Option<Self> {
        let normalized = value.trim();
        if normalized.is_empty() {
            return None;
        }

        Some(match normalized {
            "child" => Self::Child,
            "senior" => Self::Senior,
            "disability1to3" => Self::Disability1To3,
            "disability4to6" => Self::Disability4To6,
            "ktx" => Self::KtxOnly,
            _ => Self::Unknown(normalized.to_string()),
        })
    }

    pub fn as_legacy_token(&self) -> &str {
        match self {
            Self::Child => "child",
            Self::Senior => "senior",
            Self::Disability1To3 => "disability1to3",
            Self::Disability4To6 => "disability4to6",
            Self::KtxOnly => "ktx",
            Self::Unknown(value) => value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationOptions {
    pub options: Vec<ReservationOption>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct TelegramSettings {
    pub token: String,
    pub chat_id: String,
    pub telegram_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRef {
    pub namespace: String,
    pub key: String,
}

impl KeyRef {
    pub fn new(namespace: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            key: key.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMapping {
    pub canonical: KeyRef,
    pub legacy: Vec<KeyRef>,
}

impl FieldMapping {
    pub fn new(canonical: KeyRef, legacy: Vec<KeyRef>) -> Self {
        Self { canonical, legacy }
    }
}

pub fn login_field_mappings(rail: RailProvider) -> [FieldMapping; 3] {
    let scope = format!("secure/login/{}", rail.canonical_slug());
    let legacy = rail.legacy_namespace();

    [
        FieldMapping::new(
            KeyRef::new(scope.clone(), "user_id"),
            vec![KeyRef::new(legacy, "id")],
        ),
        FieldMapping::new(
            KeyRef::new(scope.clone(), "password"),
            vec![KeyRef::new(legacy, "pass")],
        ),
        FieldMapping::new(
            KeyRef::new(scope, "login_ok"),
            vec![KeyRef::new(legacy, "ok")],
        ),
    ]
}

pub fn card_field_mappings() -> [FieldMapping; 5] {
    [
        FieldMapping::new(
            KeyRef::new("secure/card", "number"),
            vec![KeyRef::new("card", "number")],
        ),
        FieldMapping::new(
            KeyRef::new("secure/card", "password"),
            vec![KeyRef::new("card", "password")],
        ),
        FieldMapping::new(
            KeyRef::new("secure/card", "birthday"),
            vec![KeyRef::new("card", "birthday")],
        ),
        FieldMapping::new(
            KeyRef::new("secure/card", "expire"),
            vec![KeyRef::new("card", "expire")],
        ),
        FieldMapping::new(
            KeyRef::new("secure/card", "card_ok"),
            vec![KeyRef::new("card", "ok")],
        ),
    ]
}

pub fn station_field_mapping(rail: RailProvider) -> FieldMapping {
    FieldMapping::new(
        KeyRef::new(
            format!("secure/station/{}", rail.canonical_slug()),
            "selected",
        ),
        vec![KeyRef::new(rail.legacy_namespace(), "station")],
    )
}

pub fn options_field_mapping() -> FieldMapping {
    FieldMapping::new(
        KeyRef::new("secure/options", "reservation"),
        vec![KeyRef::new("SRT", "options")],
    )
}

pub fn telegram_field_mappings() -> [FieldMapping; 3] {
    [
        FieldMapping::new(
            KeyRef::new("secure/telegram", "token"),
            vec![KeyRef::new("telegram", "token")],
        ),
        FieldMapping::new(
            KeyRef::new("secure/telegram", "chat_id"),
            vec![KeyRef::new("telegram", "chat_id")],
        ),
        FieldMapping::new(
            KeyRef::new("secure/telegram", "telegram_ok"),
            vec![KeyRef::new("telegram", "ok")],
        ),
    ]
}

pub fn parse_bool_flag(value: Option<String>) -> bool {
    match value {
        Some(raw) => {
            let normalized = raw.trim();
            normalized == "1"
                || normalized.eq_ignore_ascii_case("true")
                || normalized.eq_ignore_ascii_case("yes")
        }
        None => false,
    }
}

pub fn serialize_bool_flag(value: bool) -> &'static str {
    if value {
        "1"
    } else {
        "0"
    }
}

pub fn mask_secret(value: &str) -> &'static str {
    if value.is_empty() {
        "<empty>"
    } else {
        "<redacted>"
    }
}

impl fmt::Debug for LoginCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginCredentials")
            .field("user_id", &mask_secret(&self.user_id))
            .field("password", &mask_secret(&self.password))
            .field("login_ok", &self.login_ok)
            .finish()
    }
}

impl fmt::Debug for CardSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CardSettings")
            .field("number", &mask_secret(&self.number))
            .field("password", &mask_secret(&self.password))
            .field("birthday", &mask_secret(&self.birthday))
            .field("expire", &mask_secret(&self.expire))
            .field("card_ok", &self.card_ok)
            .finish()
    }
}

impl fmt::Debug for TelegramSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TelegramSettings")
            .field("token", &mask_secret(&self.token))
            .field("chat_id", &mask_secret(&self.chat_id))
            .field("telegram_ok", &self.telegram_ok)
            .finish()
    }
}
