use aes::{Aes128, Aes192, Aes256};
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use cbc::cipher::{
    block_padding::Pkcs7, BlockCipher, BlockEncrypt, BlockEncryptMut, KeyInit, KeyIvInit,
};
use serde_json::Value;
use std::fmt;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const KTX_LOGIN_ENDPOINT: &str =
    "https://smart.letskorail.com:443/classes/com.korail.mobile.login.Login";
pub const KTX_SEARCH_SCHEDULE_ENDPOINT: &str =
    "https://smart.letskorail.com:443/classes/com.korail.mobile.seatMovie.ScheduleView";
pub const KTX_CODE_ENDPOINT: &str =
    "https://smart.letskorail.com:443/classes/com.korail.mobile.common.code.do";
pub const KTX_NETFUNNEL_ENDPOINT: &str = "http://nf.letskorail.com/ts.wseq";

pub const KTX_DEVICE: &str = "AD";
pub const KTX_VERSION: &str = "240531001";
pub const KTX_APP_KEY: &str = "korail1234567890";
pub const KTX_TRAIN_TYPE_ALL: &str = "109";

pub const NETFUNNEL_WAIT_STATUS_PASS: &str = "200";
pub const NETFUNNEL_WAIT_STATUS_FAIL: &str = "201";
pub const NETFUNNEL_ALREADY_COMPLETED: &str = "502";

const NETFUNNEL_OP_GET_TIDCHK_ENTER: &str = "5101";
const NETFUNNEL_OP_CHK_ENTER: &str = "5002";
const NETFUNNEL_OP_SET_COMPLETE: &str = "5004";

const NEED_TO_LOGIN_CODES: &[&str] = &["P058"];
const NO_RESULTS_CODES: &[&str] = &["P100", "WRG000000", "WRD000061", "WRT300005"];
const SOLD_OUT_CODES: &[&str] = &["IRT010110", "ERR211161"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KtxErrorKind {
    NeedToLogin,
    NoResults,
    SoldOut,
    Korail,
    InvalidResponse,
    Transport,
    Crypto,
    NetFunnel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxError {
    pub kind: KtxErrorKind,
    pub code: Option<String>,
    pub message: String,
}

impl KtxError {
    fn new(kind: KtxErrorKind, code: Option<String>, message: impl Into<String>) -> Self {
        Self {
            kind,
            code,
            message: message.into(),
        }
    }

    fn need_to_login(code: Option<String>) -> Self {
        Self::new(KtxErrorKind::NeedToLogin, code, "Need to Login")
    }

    fn no_results(code: Option<String>) -> Self {
        Self::new(KtxErrorKind::NoResults, code, "No Results")
    }

    fn sold_out(code: Option<String>) -> Self {
        Self::new(KtxErrorKind::SoldOut, code, "Sold out")
    }

    fn korail(code: Option<String>, message: impl Into<String>) -> Self {
        Self::new(KtxErrorKind::Korail, code, message)
    }

    fn invalid_response(message: impl Into<String>) -> Self {
        Self::new(KtxErrorKind::InvalidResponse, None, message)
    }

    fn transport(message: impl Into<String>) -> Self {
        Self::new(KtxErrorKind::Transport, None, message)
    }

    fn crypto(message: impl Into<String>) -> Self {
        Self::new(KtxErrorKind::Crypto, None, message)
    }

    fn netfunnel(message: impl Into<String>) -> Self {
        Self::new(KtxErrorKind::NetFunnel, None, message)
    }
}

impl fmt::Display for KtxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.code {
            Some(code) => write!(f, "{} ({code})", self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl std::error::Error for KtxError {}

pub trait KtxTransport {
    fn post_form(&self, endpoint: &str, form: &[(String, String)]) -> Result<String, String>;
    fn get_query(&self, endpoint: &str, query: &[(String, String)]) -> Result<String, String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxClientProfile {
    pub device: String,
    pub version: String,
    pub key: String,
}

impl Default for KtxClientProfile {
    fn default() -> Self {
        Self {
            device: KTX_DEVICE.to_string(),
            version: KTX_VERSION.to_string(),
            key: KTX_APP_KEY.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxCredentials {
    pub member_no: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxEncryptionContext {
    pub idx: String,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxEncryptedPassword {
    pub idx: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxLoginSuccess {
    pub membership_number: String,
    pub name: String,
    pub email: String,
    pub phone_number: String,
}

pub fn fetch_encryption_context<T: KtxTransport>(
    transport: &T,
) -> Result<KtxEncryptionContext, KtxError> {
    let form = vec![("code".to_string(), "app.login.cphd".to_string())];
    let body = transport
        .post_form(KTX_CODE_ENDPOINT, &form)
        .map_err(KtxError::transport)?;

    let payload = parse_json(&body, "KTX encryption key response")?;
    if payload.get("strResult").and_then(Value::as_str) != Some("SUCC") {
        return Err(KtxError::invalid_response(
            "KTX encryption key request did not return SUCC",
        ));
    }

    let Some(key_data) = payload.get("app.login.cphd").and_then(Value::as_object) else {
        return Err(KtxError::invalid_response(
            "KTX encryption key response missing app.login.cphd payload",
        ));
    };

    let idx = key_data
        .get("idx")
        .and_then(value_to_string)
        .ok_or_else(|| {
            KtxError::invalid_response("KTX encryption key response missing idx value")
        })?;
    let key = key_data
        .get("key")
        .and_then(value_to_string)
        .ok_or_else(|| {
            KtxError::invalid_response("KTX encryption key response missing key value")
        })?;

    Ok(KtxEncryptionContext { idx, key })
}

pub fn encrypt_password(password: &str, key: &str) -> Result<String, KtxError> {
    let encrypted = encrypt_password_bytes(password.as_bytes(), key.as_bytes())?;
    let first_pass = BASE64_STANDARD.encode(encrypted);
    Ok(BASE64_STANDARD.encode(first_pass.as_bytes()))
}

pub fn encrypt_password_for_login<T: KtxTransport>(
    transport: &T,
    password: &str,
) -> Result<KtxEncryptedPassword, KtxError> {
    let context = fetch_encryption_context(transport)?;
    let encrypted = encrypt_password(password, &context.key)?;

    Ok(KtxEncryptedPassword {
        idx: context.idx,
        value: encrypted,
    })
}

pub fn determine_input_flag(member_no: &str) -> &'static str {
    if looks_like_email(member_no) {
        "5"
    } else if looks_like_phone_number(member_no) {
        "4"
    } else {
        "2"
    }
}

pub fn login<T: KtxTransport>(
    transport: &T,
    profile: &KtxClientProfile,
    credentials: &KtxCredentials,
) -> Result<KtxLoginSuccess, KtxError> {
    let encrypted = encrypt_password_for_login(transport, &credentials.password)?;
    let form = vec![
        ("Device".to_string(), profile.device.clone()),
        ("Version".to_string(), profile.version.clone()),
        ("Key".to_string(), profile.key.clone()),
        ("txtMemberNo".to_string(), credentials.member_no.clone()),
        ("txtPwd".to_string(), encrypted.value),
        (
            "txtInputFlg".to_string(),
            determine_input_flag(&credentials.member_no).to_string(),
        ),
        ("idx".to_string(), encrypted.idx),
    ];

    let body = transport
        .post_form(KTX_LOGIN_ENDPOINT, &form)
        .map_err(KtxError::transport)?;
    let payload = parse_json(&body, "KTX login response")?;

    if payload.get("strResult").and_then(Value::as_str) == Some("SUCC")
        && payload.get("strMbCrdNo").is_some()
    {
        return Ok(KtxLoginSuccess {
            membership_number: payload
                .get("strMbCrdNo")
                .and_then(value_to_string)
                .unwrap_or_default(),
            name: payload
                .get("strCustNm")
                .and_then(value_to_string)
                .unwrap_or_default(),
            email: payload
                .get("strEmailAdr")
                .and_then(value_to_string)
                .unwrap_or_default(),
            phone_number: payload
                .get("strCpNo")
                .and_then(value_to_string)
                .unwrap_or_default(),
        });
    }

    result_check(&payload)?;
    Err(KtxError::invalid_response(
        "KTX login failed without membership marker",
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxPassengerCounts {
    pub adult: u32,
    pub child: u32,
    pub toddler: u32,
    pub senior: u32,
    pub disability1to3: u32,
    pub disability4to6: u32,
}

impl Default for KtxPassengerCounts {
    fn default() -> Self {
        Self {
            adult: 1,
            child: 0,
            toddler: 0,
            senior: 0,
            disability1to3: 0,
            disability4to6: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxSearchRequest {
    pub departure: String,
    pub arrival: String,
    pub date: String,
    pub time: String,
    pub train_type: String,
    pub passenger_counts: KtxPassengerCounts,
    pub include_no_seats: bool,
    pub include_waiting_list: bool,
    pub membership_number: Option<String>,
}

impl KtxSearchRequest {
    pub fn new(
        departure: impl Into<String>,
        arrival: impl Into<String>,
        date: impl Into<String>,
        time: impl Into<String>,
    ) -> Self {
        Self {
            departure: departure.into(),
            arrival: arrival.into(),
            date: date.into(),
            time: time.into(),
            train_type: KTX_TRAIN_TYPE_ALL.to_string(),
            passenger_counts: KtxPassengerCounts::default(),
            include_no_seats: false,
            include_waiting_list: false,
            membership_number: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxTrain {
    pub train_type: String,
    pub train_type_name: String,
    pub train_group: String,
    pub train_no: String,
    pub dep_name: String,
    pub dep_code: String,
    pub dep_date: String,
    pub dep_time: String,
    pub arr_name: String,
    pub arr_code: String,
    pub arr_date: String,
    pub arr_time: String,
    pub run_date: String,
    pub reserve_possible: String,
    pub reserve_possible_name: String,
    pub special_seat: String,
    pub general_seat: String,
    pub wait_reserve_flag: Option<i32>,
}

impl KtxTrain {
    fn from_json(value: &Value) -> Self {
        let wait_reserve_flag = value
            .get("h_wait_rsv_flg")
            .and_then(value_to_string)
            .and_then(|raw| raw.parse::<i32>().ok());

        Self {
            train_type: read_field(value, "h_trn_clsf_cd"),
            train_type_name: read_field(value, "h_trn_clsf_nm"),
            train_group: read_field(value, "h_trn_gp_cd"),
            train_no: read_field(value, "h_trn_no"),
            dep_name: read_field(value, "h_dpt_rs_stn_nm"),
            dep_code: read_field(value, "h_dpt_rs_stn_cd"),
            dep_date: read_field(value, "h_dpt_dt"),
            dep_time: read_field(value, "h_dpt_tm"),
            arr_name: read_field(value, "h_arv_rs_stn_nm"),
            arr_code: read_field(value, "h_arv_rs_stn_cd"),
            arr_date: read_field(value, "h_arv_dt"),
            arr_time: read_field(value, "h_arv_tm"),
            run_date: read_field(value, "h_run_dt"),
            reserve_possible: read_field(value, "h_rsv_psb_flg"),
            reserve_possible_name: read_field(value, "h_rsv_psb_nm"),
            special_seat: read_field(value, "h_spe_rsv_cd"),
            general_seat: read_field(value, "h_gen_rsv_cd"),
            wait_reserve_flag,
        }
    }

    pub fn has_special_seat(&self) -> bool {
        self.special_seat == "11"
    }

    pub fn has_general_seat(&self) -> bool {
        self.general_seat == "11"
    }

    pub fn has_seat(&self) -> bool {
        self.has_general_seat() || self.has_special_seat()
    }

    pub fn has_waiting_list(&self) -> bool {
        self.wait_reserve_flag == Some(9)
    }
}

pub fn search_train<T: KtxTransport>(
    transport: &T,
    profile: &KtxClientProfile,
    request: &KtxSearchRequest,
) -> Result<Vec<KtxTrain>, KtxError> {
    let query = vec![
        ("Device".to_string(), profile.device.clone()),
        ("Version".to_string(), profile.version.clone()),
        ("Sid".to_string(), "".to_string()),
        ("txtMenuId".to_string(), "11".to_string()),
        ("radJobId".to_string(), "1".to_string()),
        ("selGoTrain".to_string(), request.train_type.clone()),
        ("txtTrnGpCd".to_string(), request.train_type.clone()),
        ("txtGoStart".to_string(), request.departure.clone()),
        ("txtGoEnd".to_string(), request.arrival.clone()),
        ("txtGoAbrdDt".to_string(), request.date.clone()),
        ("txtGoHour".to_string(), request.time.clone()),
        (
            "txtPsgFlg_1".to_string(),
            request.passenger_counts.adult.to_string(),
        ),
        (
            "txtPsgFlg_2".to_string(),
            (request.passenger_counts.child + request.passenger_counts.toddler).to_string(),
        ),
        (
            "txtPsgFlg_3".to_string(),
            request.passenger_counts.senior.to_string(),
        ),
        (
            "txtPsgFlg_4".to_string(),
            request.passenger_counts.disability1to3.to_string(),
        ),
        (
            "txtPsgFlg_5".to_string(),
            request.passenger_counts.disability4to6.to_string(),
        ),
        ("txtSeatAttCd_2".to_string(), "000".to_string()),
        ("txtSeatAttCd_3".to_string(), "000".to_string()),
        ("txtSeatAttCd_4".to_string(), "015".to_string()),
        ("ebizCrossCheck".to_string(), "N".to_string()),
        ("srtCheckYn".to_string(), "N".to_string()),
        ("rtYn".to_string(), "N".to_string()),
        ("adjStnScdlOfrFlg".to_string(), "N".to_string()),
        (
            "mbCrdNo".to_string(),
            request.membership_number.clone().unwrap_or_default(),
        ),
    ];

    let body = transport
        .get_query(KTX_SEARCH_SCHEDULE_ENDPOINT, &query)
        .map_err(KtxError::transport)?;
    let payload = parse_json(&body, "KTX search response")?;

    result_check(&payload)?;

    let mut trains = payload
        .get("trn_infos")
        .and_then(|value| value.get("trn_info"))
        .and_then(Value::as_array)
        .map(|entries| entries.iter().map(KtxTrain::from_json).collect::<Vec<_>>())
        .unwrap_or_default();

    trains.retain(|train| {
        let mut include = train.has_seat();
        if request.include_no_seats {
            include = include || !train.has_seat();
        }
        if request.include_waiting_list {
            include = include || train.has_waiting_list();
        }
        include
    });

    if trains.is_empty() {
        return Err(KtxError::no_results(None));
    }

    Ok(trains)
}

pub fn result_check(payload: &Value) -> Result<(), KtxError> {
    if payload.get("strResult").and_then(Value::as_str) != Some("FAIL") {
        return Ok(());
    }

    let code = payload.get("h_msg_cd").and_then(value_to_string);
    let message = payload
        .get("h_msg_txt")
        .and_then(value_to_string)
        .unwrap_or_else(|| "KTX request failed".to_string());

    match code.as_deref() {
        Some(code) if NO_RESULTS_CODES.contains(&code) => {
            Err(KtxError::no_results(code_to_owned(code)))
        }
        Some(code) if NEED_TO_LOGIN_CODES.contains(&code) => {
            Err(KtxError::need_to_login(code_to_owned(code)))
        }
        Some(code) if SOLD_OUT_CODES.contains(&code) => {
            Err(KtxError::sold_out(code_to_owned(code)))
        }
        _ => Err(KtxError::korail(code, message)),
    }
}

pub trait NetFunnelTransport {
    fn get_wait_response(
        &self,
        endpoint: &str,
        params: &[(String, String)],
    ) -> Result<String, String>;
}

pub trait NetFunnelClock {
    fn now_seconds(&self) -> u64;
}

pub trait NetFunnelSleep {
    fn sleep_one_second(&self);
}

pub struct SystemNetFunnelClock;

impl NetFunnelClock for SystemNetFunnelClock {
    fn now_seconds(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_else(|_| Duration::from_secs(0))
            .as_secs()
    }
}

pub struct ThreadNetFunnelSleep;

impl NetFunnelSleep for ThreadNetFunnelSleep {
    fn sleep_one_second(&self) {
        thread::sleep(Duration::from_secs(1));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NetFunnelResponse {
    status: String,
    key: Option<String>,
    nwait: Option<String>,
}

pub struct NetFunnelHelper<T, C, S> {
    transport: T,
    clock: C,
    sleeper: S,
    cached_key: Option<String>,
    last_fetch_time: u64,
    cache_ttl: u64,
}

impl<T, C, S> NetFunnelHelper<T, C, S>
where
    T: NetFunnelTransport,
    C: NetFunnelClock,
    S: NetFunnelSleep,
{
    pub fn new(transport: T, clock: C, sleeper: S) -> Self {
        Self {
            transport,
            clock,
            sleeper,
            cached_key: None,
            last_fetch_time: 0,
            cache_ttl: 50,
        }
    }

    pub fn with_cache_ttl(mut self, cache_ttl: u64) -> Self {
        self.cache_ttl = cache_ttl;
        self
    }

    pub fn cached_key(&self) -> Option<&str> {
        self.cached_key.as_deref()
    }

    pub fn clear(&mut self) {
        self.cached_key = None;
        self.last_fetch_time = 0;
    }

    pub fn run(&mut self) -> Result<String, KtxError> {
        let current_time = self.clock.now_seconds();
        if self.is_cache_valid(current_time) {
            return self
                .cached_key
                .clone()
                .ok_or_else(|| KtxError::netfunnel("NetFunnel cache was valid but empty"));
        }

        let result = (|| {
            let mut response = self.start()?;
            self.cached_key = response.key.clone();
            self.last_fetch_time = current_time;

            while response.status == NETFUNNEL_WAIT_STATUS_FAIL {
                self.sleeper.sleep_one_second();
                response = self.check()?;
                self.cached_key = response.key.clone();
            }

            let complete_response = self.complete()?;
            if complete_response.status == NETFUNNEL_WAIT_STATUS_PASS
                || complete_response.status == NETFUNNEL_ALREADY_COMPLETED
            {
                return self
                    .cached_key
                    .clone()
                    .ok_or_else(|| KtxError::netfunnel("NetFunnel completed without key"));
            }

            Err(KtxError::netfunnel("Failed to complete NetFunnel"))
        })();

        if result.is_err() {
            self.clear();
        }

        result
    }

    fn is_cache_valid(&self, current_time: u64) -> bool {
        self.cached_key.is_some()
            && current_time.saturating_sub(self.last_fetch_time) < self.cache_ttl
    }

    fn start(&self) -> Result<NetFunnelResponse, KtxError> {
        self.make_request(NETFUNNEL_OP_GET_TIDCHK_ENTER)
    }

    fn check(&self) -> Result<NetFunnelResponse, KtxError> {
        self.make_request(NETFUNNEL_OP_CHK_ENTER)
    }

    fn complete(&self) -> Result<NetFunnelResponse, KtxError> {
        self.make_request(NETFUNNEL_OP_SET_COMPLETE)
    }

    fn make_request(&self, opcode: &str) -> Result<NetFunnelResponse, KtxError> {
        let params = self.build_params(opcode);
        let response_text = self
            .transport
            .get_wait_response(KTX_NETFUNNEL_ENDPOINT, &params)
            .map_err(KtxError::netfunnel)?;
        Self::parse_netfunnel_response(&response_text)
    }

    fn build_params(&self, opcode: &str) -> Vec<(String, String)> {
        let mut params = vec![("opcode".to_string(), opcode.to_string())];

        if opcode == NETFUNNEL_OP_GET_TIDCHK_ENTER || opcode == NETFUNNEL_OP_CHK_ENTER {
            params.push(("sid".to_string(), "service_1".to_string()));
            params.push(("aid".to_string(), "act_8".to_string()));
            if opcode == NETFUNNEL_OP_CHK_ENTER {
                params.push((
                    "key".to_string(),
                    self.cached_key.clone().unwrap_or_default(),
                ));
                params.push(("ttl".to_string(), "1".to_string()));
            }
        } else if opcode == NETFUNNEL_OP_SET_COMPLETE {
            params.push((
                "key".to_string(),
                self.cached_key.clone().unwrap_or_default(),
            ));
        }

        params
    }

    fn parse_netfunnel_response(response: &str) -> Result<NetFunnelResponse, KtxError> {
        let Some((status, params)) = response.split_once(':') else {
            return Err(KtxError::netfunnel("Failed to parse NetFunnel response"));
        };

        if params.is_empty() {
            return Err(KtxError::netfunnel("Failed to parse NetFunnel response"));
        }

        let mut key = None;
        let mut nwait = None;

        for entry in params.split('&') {
            let Some((name, value)) = entry.split_once('=') else {
                continue;
            };

            if name == "key" {
                key = Some(value.to_string());
            }
            if name == "nwait" {
                nwait = Some(value.to_string());
            }
        }

        Ok(NetFunnelResponse {
            status: status.to_string(),
            key,
            nwait,
        })
    }
}

fn parse_json(body: &str, context: &str) -> Result<Value, KtxError> {
    serde_json::from_str(body)
        .map_err(|err| KtxError::invalid_response(format!("{context} parse failed: {err}")))
}

fn read_field(value: &Value, key: &str) -> String {
    value.get(key).and_then(value_to_string).unwrap_or_default()
}

fn value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::String(raw) => Some(raw.clone()),
        Value::Number(raw) => Some(raw.to_string()),
        Value::Bool(raw) => Some(raw.to_string()),
        _ => None,
    }
}

fn code_to_owned(code: &str) -> Option<String> {
    Some(code.to_string())
}

fn looks_like_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty() && !domain.is_empty() && domain.split('.').all(|part| !part.is_empty())
}

fn looks_like_phone_number(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    if parts.len() != 3 {
        return false;
    }

    let area = parts[0];
    let middle = parts[1];
    let serial = parts[2];

    area.len() == 3
        && (middle.len() == 3 || middle.len() == 4)
        && serial.len() == 4
        && area.chars().all(|ch| ch.is_ascii_digit())
        && middle.chars().all(|ch| ch.is_ascii_digit())
        && serial.chars().all(|ch| ch.is_ascii_digit())
}

fn encrypt_password_bytes(plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>, KtxError> {
    if key.len() < 16 {
        return Err(KtxError::crypto(
            "KTX encryption key must be at least 16 bytes",
        ));
    }

    let iv = &key[..16];
    match key.len() {
        16 => encrypt_with_cipher::<Aes128>(key, iv, plaintext),
        24 => encrypt_with_cipher::<Aes192>(key, iv, plaintext),
        32 => encrypt_with_cipher::<Aes256>(key, iv, plaintext),
        _ => Err(KtxError::crypto(
            "KTX encryption key must be 16, 24, or 32 bytes",
        )),
    }
}

fn encrypt_with_cipher<C>(key: &[u8], iv: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, KtxError>
where
    C: BlockCipher + BlockEncrypt + KeyInit,
{
    let cipher = cbc::Encryptor::<C>::new_from_slices(key, iv)
        .map_err(|err| KtxError::crypto(format!("KTX cipher setup failed: {err}")))?;
    let mut buffer = vec![0_u8; plaintext.len() + 16];
    buffer[..plaintext.len()].copy_from_slice(plaintext);

    let encrypted = cipher
        .encrypt_padded_mut::<Pkcs7>(&mut buffer, plaintext.len())
        .map_err(|err| KtxError::crypto(format!("KTX encryption failed: {err}")))?;

    Ok(encrypted.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    #[derive(Default)]
    struct RecordingTransport {
        post_responses: RefCell<VecDeque<String>>,
        get_response: RefCell<Option<String>>,
        post_calls: RefCell<Vec<(String, Vec<(String, String)>)>>,
        get_calls: RefCell<Vec<(String, Vec<(String, String)>)>>,
    }

    impl RecordingTransport {
        fn with_post_responses(responses: &[&str]) -> Self {
            Self {
                post_responses: RefCell::new(
                    responses
                        .iter()
                        .map(|response| (*response).to_string())
                        .collect::<VecDeque<_>>(),
                ),
                ..Self::default()
            }
        }

        fn with_get_response(response: &str) -> Self {
            Self {
                get_response: RefCell::new(Some(response.to_string())),
                ..Self::default()
            }
        }
    }

    impl KtxTransport for RecordingTransport {
        fn post_form(&self, endpoint: &str, form: &[(String, String)]) -> Result<String, String> {
            self.post_calls
                .borrow_mut()
                .push((endpoint.to_string(), form.to_vec()));

            self.post_responses
                .borrow_mut()
                .pop_front()
                .ok_or_else(|| "no post response configured".to_string())
        }

        fn get_query(&self, endpoint: &str, query: &[(String, String)]) -> Result<String, String> {
            self.get_calls
                .borrow_mut()
                .push((endpoint.to_string(), query.to_vec()));
            self.get_response
                .borrow()
                .clone()
                .ok_or_else(|| "no get response configured".to_string())
        }
    }

    struct MockNetFunnelTransport {
        responses: RefCell<VecDeque<String>>,
        requests: RefCell<Vec<Vec<(String, String)>>>,
    }

    impl MockNetFunnelTransport {
        fn new(responses: &[&str]) -> Self {
            Self {
                responses: RefCell::new(
                    responses
                        .iter()
                        .map(|response| (*response).to_string())
                        .collect::<VecDeque<_>>(),
                ),
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl NetFunnelTransport for MockNetFunnelTransport {
        fn get_wait_response(
            &self,
            _endpoint: &str,
            params: &[(String, String)],
        ) -> Result<String, String> {
            self.requests.borrow_mut().push(params.to_vec());
            self.responses
                .borrow_mut()
                .pop_front()
                .ok_or_else(|| "no NetFunnel response configured".to_string())
        }
    }

    #[derive(Clone)]
    struct MockClock {
        now_seconds: Rc<Cell<u64>>,
    }

    impl MockClock {
        fn new(now_seconds: u64) -> Self {
            Self {
                now_seconds: Rc::new(Cell::new(now_seconds)),
            }
        }

        fn set(&self, value: u64) {
            self.now_seconds.set(value);
        }
    }

    impl NetFunnelClock for MockClock {
        fn now_seconds(&self) -> u64 {
            self.now_seconds.get()
        }
    }

    #[derive(Clone)]
    struct CountingSleeper {
        sleep_calls: Rc<Cell<u32>>,
    }

    impl CountingSleeper {
        fn new() -> Self {
            Self {
                sleep_calls: Rc::new(Cell::new(0)),
            }
        }

        fn calls(&self) -> u32 {
            self.sleep_calls.get()
        }
    }

    impl NetFunnelSleep for CountingSleeper {
        fn sleep_one_second(&self) {
            self.sleep_calls.set(self.sleep_calls.get() + 1);
        }
    }

    fn form_value<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
        pairs
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    fn sha256_hex(value: &str) -> String {
        let mut hasher = Sha256::default();
        hasher.update(value.as_bytes());
        let digest = hasher.finalize();
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    }

    #[test]
    fn ktx_encrypt_password_golden() {
        let fixture = serde_json::from_str::<Value>(include_str!(
            "../tests/fixtures/ktx_encrypt_password_golden.json"
        ))
        .expect("golden fixture should parse");

        let password = fixture
            .get("password")
            .and_then(Value::as_str)
            .expect("fixture must include password");
        let key = fixture
            .get("key")
            .and_then(Value::as_str)
            .expect("fixture must include key");
        let expected = fixture
            .get("expected")
            .and_then(Value::as_str)
            .expect("fixture must include expected encrypted payload");
        let expected_sha256 = fixture
            .get("expected_sha256")
            .and_then(Value::as_str)
            .expect("fixture must include expected sha256");

        let encrypted = encrypt_password(password, key).expect("encryption should succeed");
        let encrypted_hash = sha256_hex(&encrypted);

        println!("encrypted={encrypted}");
        println!("sha256={encrypted_hash}");

        assert_eq!(encrypted, expected, "encrypted payload should stay stable");
        assert_eq!(
            encrypted_hash, expected_sha256,
            "encrypted payload hash should stay stable"
        );
    }

    #[test]
    fn ktx_login_fetches_key_and_encrypts_password() {
        let transport = RecordingTransport::with_post_responses(&[
            r#"{"strResult":"SUCC","app.login.cphd":{"idx":"42","key":"0123456789abcdef"}}"#,
            r#"{"strResult":"SUCC","strMbCrdNo":"MEM001","strCustNm":"Tester","strEmailAdr":"tester@example.com","strCpNo":"010-1111-2222"}"#,
        ]);

        let profile = KtxClientProfile::default();
        let credentials = KtxCredentials {
            member_no: "tester@example.com".to_string(),
            password: "P@ssw0rd!".to_string(),
        };

        let login_success = login(&transport, &profile, &credentials)
            .expect("login should succeed with fixture responses");
        assert_eq!(login_success.membership_number, "MEM001");

        let post_calls = transport.post_calls.borrow();
        assert_eq!(
            post_calls.len(),
            2,
            "code + login calls should be performed"
        );

        assert_eq!(
            post_calls[0].0, KTX_CODE_ENDPOINT,
            "first call should fetch key"
        );
        assert_eq!(
            form_value(&post_calls[0].1, "code"),
            Some("app.login.cphd"),
            "key-fetch code should match legacy endpoint payload"
        );

        assert_eq!(
            post_calls[1].0, KTX_LOGIN_ENDPOINT,
            "second call should login"
        );
        assert_eq!(form_value(&post_calls[1].1, "idx"), Some("42"));
        assert_eq!(
            form_value(&post_calls[1].1, "txtInputFlg"),
            Some("5"),
            "email id should map to txtInputFlg=5"
        );
        assert!(
            form_value(&post_calls[1].1, "txtPwd")
                .expect("encrypted password field should exist")
                .len()
                > credentials.password.len()
        );
    }

    #[test]
    fn ktx_result_check_maps_known_codes() {
        let no_results =
            serde_json::json!({"strResult":"FAIL","h_msg_cd":"WRG000000","h_msg_txt":"none"});
        let need_login =
            serde_json::json!({"strResult":"FAIL","h_msg_cd":"P058","h_msg_txt":"need login"});
        let sold_out =
            serde_json::json!({"strResult":"FAIL","h_msg_cd":"ERR211161","h_msg_txt":"sold"});

        let no_results_error = result_check(&no_results).expect_err("should map no-results");
        let need_login_error = result_check(&need_login).expect_err("should map need-login");
        let sold_out_error = result_check(&sold_out).expect_err("should map sold-out");

        assert_eq!(no_results_error.kind, KtxErrorKind::NoResults);
        assert_eq!(need_login_error.kind, KtxErrorKind::NeedToLogin);
        assert_eq!(sold_out_error.kind, KtxErrorKind::SoldOut);
    }

    #[test]
    fn ktx_search_train_filters_using_seat_and_waiting_flags() {
        let response = r#"{
            "strResult":"SUCC",
            "trn_infos":{
                "trn_info":[
                    {
                        "h_trn_no":"101",
                        "h_spe_rsv_cd":"00",
                        "h_gen_rsv_cd":"11",
                        "h_wait_rsv_flg":"0"
                    },
                    {
                        "h_trn_no":"102",
                        "h_spe_rsv_cd":"00",
                        "h_gen_rsv_cd":"00",
                        "h_wait_rsv_flg":"9"
                    },
                    {
                        "h_trn_no":"103",
                        "h_spe_rsv_cd":"00",
                        "h_gen_rsv_cd":"00",
                        "h_wait_rsv_flg":"0"
                    }
                ]
            }
        }"#;
        let transport = RecordingTransport::with_get_response(response);

        let mut request = KtxSearchRequest::new("SEOUL", "BUSAN", "20260601", "080000");
        request.include_waiting_list = true;
        request.membership_number = Some("MEM001".to_string());

        let trains = search_train(&transport, &KtxClientProfile::default(), &request)
            .expect("search should succeed");
        let train_numbers = trains
            .iter()
            .map(|train| train.train_no.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            train_numbers,
            vec!["101", "102"],
            "default seat filter plus waiting-list flag should include expected trains"
        );

        let get_calls = transport.get_calls.borrow();
        assert_eq!(get_calls.len(), 1);
        assert_eq!(get_calls[0].0, KTX_SEARCH_SCHEDULE_ENDPOINT);
        assert_eq!(form_value(&get_calls[0].1, "srtCheckYn"), Some("N"));
        assert_eq!(form_value(&get_calls[0].1, "rtYn"), Some("N"));
        assert_eq!(form_value(&get_calls[0].1, "mbCrdNo"), Some("MEM001"));
    }

    #[test]
    fn ktx_search_train_returns_no_results_after_filtering() {
        let response = r#"{
            "strResult":"SUCC",
            "trn_infos":{
                "trn_info":[
                    {
                        "h_trn_no":"109",
                        "h_spe_rsv_cd":"00",
                        "h_gen_rsv_cd":"00",
                        "h_wait_rsv_flg":"0"
                    }
                ]
            }
        }"#;
        let transport = RecordingTransport::with_get_response(response);
        let request = KtxSearchRequest::new("SEOUL", "BUSAN", "20260601", "080000");

        let error = search_train(&transport, &KtxClientProfile::default(), &request)
            .expect_err("search with filtered empty trains should return no-results");
        assert_eq!(error.kind, KtxErrorKind::NoResults);
    }

    #[test]
    fn ktx_netfunnel_waits_and_completes() {
        let transport = MockNetFunnelTransport::new(&[
            "201:key=net-key-1&nwait=3",
            "200:key=net-key-1&nwait=0",
            "200:key=net-key-1&nwait=0",
        ]);
        let clock = MockClock::new(1_000);
        let sleeper = CountingSleeper::new();

        let mut helper = NetFunnelHelper::new(transport, clock.clone(), sleeper.clone());
        let key = helper.run().expect("netfunnel should eventually complete");

        assert_eq!(key, "net-key-1");
        assert_eq!(sleeper.calls(), 1, "wait loop should sleep once");

        let requests = helper.transport.requests.borrow();
        assert_eq!(requests.len(), 3, "start/check/complete should be called");
        assert_eq!(form_value(&requests[0], "opcode"), Some("5101"));
        assert_eq!(form_value(&requests[1], "opcode"), Some("5002"));
        assert_eq!(form_value(&requests[1], "key"), Some("net-key-1"));
        assert_eq!(form_value(&requests[1], "ttl"), Some("1"));
        assert_eq!(form_value(&requests[2], "opcode"), Some("5004"));
        assert_eq!(form_value(&requests[2], "key"), Some("net-key-1"));
    }

    #[test]
    fn ktx_netfunnel_reuses_cache_before_ttl() {
        let transport = MockNetFunnelTransport::new(&[
            "200:key=cache-key&nwait=0",
            "200:key=cache-key&nwait=0",
        ]);
        let clock = MockClock::new(5_000);
        let sleeper = CountingSleeper::new();

        let mut helper = NetFunnelHelper::new(transport, clock.clone(), sleeper);
        let first = helper.run().expect("first netfunnel run should succeed");
        assert_eq!(first, "cache-key");

        clock.set(5_020);
        let second = helper
            .run()
            .expect("second netfunnel run should use cached key");
        assert_eq!(second, "cache-key");

        let requests = helper.transport.requests.borrow();
        assert_eq!(
            requests.len(),
            2,
            "second run inside ttl should not call NetFunnel endpoint"
        );
    }
}
