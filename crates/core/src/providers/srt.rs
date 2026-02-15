use std::fmt;

pub const SRT_MAIN_ENDPOINT: &str = "https://app.srail.or.kr:443/main/main.do";
pub const SRT_LOGIN_ENDPOINT: &str = "https://app.srail.or.kr:443/apb/selectListApb01080_n.do";
pub const SRT_SEARCH_ENDPOINT: &str = "https://app.srail.or.kr:443/ara/selectListAra10007_n.do";
pub const SRT_NETFUNNEL_HOST: &str = "nf.letskorail.com";
pub const SRT_NETFUNNEL_PATH: &str = "/ts.wseq";
pub const SRT_USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 15; SM-S912N Build/AP3A.240905.015.A2; wv) AppleWebKit/537.36(KHTML, like Gecko) Version/4.0 Chrome/136.0.7103.125 Mobile Safari/537.36SRT-APP-Android V.2.0.38";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrtSearchInput {
    pub departure: String,
    pub arrival: String,
    pub date: String,
    pub time: String,
    pub passenger_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SrtProviderError {
    InvalidStation {
        departure: String,
        arrival: String,
    },
    NetFunnelParse(String),
    NetFunnelRejected {
        stage: SrtNetFunnelStage,
        status: String,
    },
    MissingNetFunnelKey,
    Transport(String),
}

impl fmt::Display for SrtProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SrtProviderError::InvalidStation { departure, arrival } => {
                write!(f, "Invalid station: \"{departure}\" or \"{arrival}\"")
            }
            SrtProviderError::NetFunnelParse(detail) => write!(f, "{detail}"),
            SrtProviderError::NetFunnelRejected { stage, status } => {
                write!(f, "NetFunnel rejected at {stage:?} with status {status}")
            }
            SrtProviderError::MissingNetFunnelKey => {
                write!(f, "NetFunnel key is missing in response")
            }
            SrtProviderError::Transport(detail) => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for SrtProviderError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrtLoginType {
    MembershipNumber,
    Email,
    Phone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrtNetFunnelStage {
    Start,
    Check,
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrtNetFunnelResult {
    pub code: String,
    pub status: String,
    pub key: Option<String>,
    pub nwait: Option<String>,
    pub ip: Option<String>,
}

pub trait SrtNetFunnelTransport {
    fn get(&self, endpoint: &str, params: &[(String, String)]) -> Result<String, String>;
}

pub fn infer_login_type(srt_id: &str) -> SrtLoginType {
    if is_email_login(srt_id) {
        return SrtLoginType::Email;
    }
    if is_phone_login(srt_id) {
        return SrtLoginType::Phone;
    }
    SrtLoginType::MembershipNumber
}

pub fn build_login_form(srt_id: &str, srt_pw: &str) -> Vec<(String, String)> {
    let login_type = infer_login_type(srt_id);
    let normalized_id = if login_type == SrtLoginType::Phone {
        srt_id.replace('-', "")
    } else {
        srt_id.to_string()
    };
    let srch_dv_cd = match login_type {
        SrtLoginType::MembershipNumber => "1",
        SrtLoginType::Email => "2",
        SrtLoginType::Phone => "3",
    };

    vec![
        ("auto".to_string(), "Y".to_string()),
        ("check".to_string(), "Y".to_string()),
        ("page".to_string(), "menu".to_string()),
        ("deviceKey".to_string(), "-".to_string()),
        ("customerYn".to_string(), "".to_string()),
        ("login_referer".to_string(), SRT_MAIN_ENDPOINT.to_string()),
        ("srchDvCd".to_string(), srch_dv_cd.to_string()),
        ("srchDvNm".to_string(), normalized_id),
        ("hmpgPwdCphd".to_string(), srt_pw.to_string()),
    ]
}

pub fn build_search_form(
    input: &SrtSearchInput,
    netfunnel_key: &str,
) -> Result<Vec<(String, String)>, SrtProviderError> {
    let departure_code =
        station_code(&input.departure).ok_or(SrtProviderError::InvalidStation {
            departure: input.departure.clone(),
            arrival: input.arrival.clone(),
        })?;
    let arrival_code = station_code(&input.arrival).ok_or(SrtProviderError::InvalidStation {
        departure: input.departure.clone(),
        arrival: input.arrival.clone(),
    })?;

    let dpt_hour = input.time.chars().take(2).collect::<String>();
    let dpt_tm1 = format!("{dpt_hour}0000");

    Ok(vec![
        ("chtnDvCd".to_string(), "1".to_string()),
        ("dptDt".to_string(), input.date.clone()),
        ("dptTm".to_string(), input.time.clone()),
        ("dptDt1".to_string(), input.date.clone()),
        ("dptTm1".to_string(), dpt_tm1),
        ("dptRsStnCd".to_string(), departure_code.to_string()),
        ("arvRsStnCd".to_string(), arrival_code.to_string()),
        ("stlbTrnClsfCd".to_string(), "05".to_string()),
        ("trnGpCd".to_string(), "109".to_string()),
        ("trnNo".to_string(), "".to_string()),
        ("psgNum".to_string(), input.passenger_count.to_string()),
        ("seatAttCd".to_string(), "015".to_string()),
        ("arriveTime".to_string(), "N".to_string()),
        ("tkDptDt".to_string(), "".to_string()),
        ("tkDptTm".to_string(), "".to_string()),
        ("tkTrnNo".to_string(), "".to_string()),
        ("tkTripChgFlg".to_string(), "".to_string()),
        ("dlayTnumAplFlg".to_string(), "Y".to_string()),
        ("netfunnelKey".to_string(), netfunnel_key.to_string()),
    ])
}

pub fn build_netfunnel_params(
    stage: SrtNetFunnelStage,
    timestamp_millis: u64,
    key: Option<&str>,
) -> Vec<(String, String)> {
    let opcode = opcode_for(stage);
    let mut params = vec![
        ("opcode".to_string(), opcode.to_string()),
        ("nfid".to_string(), "0".to_string()),
        ("prefix".to_string(), format!("NetFunnel.gRtype={opcode};")),
        ("js".to_string(), "true".to_string()),
        (timestamp_millis.to_string(), "".to_string()),
    ];

    if matches!(stage, SrtNetFunnelStage::Start | SrtNetFunnelStage::Check) {
        params.push(("sid".to_string(), "service_1".to_string()));
        params.push(("aid".to_string(), "act_10".to_string()));
        if let Some(k) = key {
            if stage == SrtNetFunnelStage::Check {
                params.push(("key".to_string(), k.to_string()));
                params.push(("ttl".to_string(), "1".to_string()));
            }
        }
    } else if let Some(k) = key {
        params.push(("key".to_string(), k.to_string()));
    }

    params
}

pub fn parse_netfunnel_response(raw: &str) -> Result<SrtNetFunnelResult, SrtProviderError> {
    let marker = "NetFunnel.gControl.result='";
    let start = raw.find(marker).ok_or_else(|| {
        SrtProviderError::NetFunnelParse("Failed to parse NetFunnel response".to_string())
    })?;
    let payload_start = start + marker.len();
    let tail = &raw[payload_start..];
    let payload_end = tail.find('\'').ok_or_else(|| {
        SrtProviderError::NetFunnelParse("Failed to parse NetFunnel response".to_string())
    })?;
    let payload = &tail[..payload_end];

    let mut parts = payload.splitn(3, ':');
    let code = parts.next().ok_or_else(|| {
        SrtProviderError::NetFunnelParse("Failed to parse NetFunnel response".to_string())
    })?;
    let status = parts.next().ok_or_else(|| {
        SrtProviderError::NetFunnelParse("Failed to parse NetFunnel response".to_string())
    })?;
    let params_str = parts.next().ok_or_else(|| {
        SrtProviderError::NetFunnelParse("Failed to parse NetFunnel response".to_string())
    })?;

    let mut key = None;
    let mut nwait = None;
    let mut ip = None;

    for kv in params_str.split('&') {
        if let Some((k, v)) = kv.split_once('=') {
            match k {
                "key" => key = Some(v.to_string()),
                "nwait" => nwait = Some(v.to_string()),
                "ip" => ip = Some(v.to_string()),
                _ => {}
            }
        }
    }

    Ok(SrtNetFunnelResult {
        code: code.to_string(),
        status: status.to_string(),
        key,
        nwait,
        ip,
    })
}

pub fn run_netfunnel<T: SrtNetFunnelTransport>(
    transport: &T,
    max_checks: usize,
) -> Result<String, SrtProviderError> {
    let mut current_timestamp = 1_000u64;
    let start_params = build_netfunnel_params(SrtNetFunnelStage::Start, current_timestamp, None);
    let mut raw = transport
        .get(&netfunnel_endpoint(None), &start_params)
        .map_err(SrtProviderError::Transport)?;
    let mut result = parse_netfunnel_response(&raw)?;

    if result.status != "200" && result.status != "201" {
        return Err(SrtProviderError::NetFunnelRejected {
            stage: SrtNetFunnelStage::Start,
            status: result.status,
        });
    }

    let mut latest_key = result.key.clone();
    let mut latest_ip = result.ip.clone();
    let mut checks = 0usize;

    while result.status == "201" {
        if checks >= max_checks {
            return Err(SrtProviderError::NetFunnelRejected {
                stage: SrtNetFunnelStage::Check,
                status: result.status,
            });
        }
        let key = latest_key
            .as_deref()
            .ok_or(SrtProviderError::MissingNetFunnelKey)?;

        checks += 1;
        current_timestamp += 1;
        let check_params =
            build_netfunnel_params(SrtNetFunnelStage::Check, current_timestamp, Some(key));
        raw = transport
            .get(&netfunnel_endpoint(latest_ip.as_deref()), &check_params)
            .map_err(SrtProviderError::Transport)?;
        result = parse_netfunnel_response(&raw)?;
        if result.key.is_some() {
            latest_key = result.key.clone();
        }
        if result.ip.is_some() {
            latest_ip = result.ip.clone();
        }
    }

    if result.status != "200" {
        return Err(SrtProviderError::NetFunnelRejected {
            stage: SrtNetFunnelStage::Check,
            status: result.status,
        });
    }

    let completion_key = latest_key.ok_or(SrtProviderError::MissingNetFunnelKey)?;

    current_timestamp += 1;
    let complete_params = build_netfunnel_params(
        SrtNetFunnelStage::Complete,
        current_timestamp,
        Some(&completion_key),
    );
    raw = transport
        .get(&netfunnel_endpoint(latest_ip.as_deref()), &complete_params)
        .map_err(SrtProviderError::Transport)?;
    let complete = parse_netfunnel_response(&raw)?;

    if complete.status == "200" || complete.status == "502" {
        return Ok(completion_key);
    }

    Err(SrtProviderError::NetFunnelRejected {
        stage: SrtNetFunnelStage::Complete,
        status: complete.status,
    })
}

fn netfunnel_endpoint(ip: Option<&str>) -> String {
    format!(
        "https://{}{}",
        ip.unwrap_or(SRT_NETFUNNEL_HOST),
        SRT_NETFUNNEL_PATH
    )
}

fn opcode_for(stage: SrtNetFunnelStage) -> &'static str {
    match stage {
        SrtNetFunnelStage::Start => "5101",
        SrtNetFunnelStage::Check => "5002",
        SrtNetFunnelStage::Complete => "5004",
    }
}

fn is_email_login(value: &str) -> bool {
    if let Some((local, domain)) = value.split_once('@') {
        return !local.is_empty() && domain.contains('.') && !domain.starts_with('.');
    }
    false
}

fn is_phone_login(value: &str) -> bool {
    let mut parts = value.split('-');
    let first = parts.next().unwrap_or_default();
    let second = parts.next().unwrap_or_default();
    let third = parts.next().unwrap_or_default();

    if parts.next().is_some() {
        return false;
    }

    let second_ok = second.len() == 3 || second.len() == 4;
    first.len() == 3
        && third.len() == 4
        && second_ok
        && first.chars().all(|c| c.is_ascii_digit())
        && second.chars().all(|c| c.is_ascii_digit())
        && third.chars().all(|c| c.is_ascii_digit())
}

fn station_code(name: &str) -> Option<&'static str> {
    match name {
        "수서" => Some("0551"),
        "동탄" => Some("0552"),
        "평택지제" => Some("0553"),
        "경주" => Some("0508"),
        "곡성" => Some("0049"),
        "공주" => Some("0514"),
        "광주송정" => Some("0036"),
        "구례구" => Some("0050"),
        "김천(구미)" => Some("0507"),
        "나주" => Some("0037"),
        "남원" => Some("0048"),
        "대전" => Some("0010"),
        "동대구" => Some("0015"),
        "마산" => Some("0059"),
        "목포" => Some("0041"),
        "밀양" => Some("0017"),
        "부산" => Some("0020"),
        "서대구" => Some("0506"),
        "순천" => Some("0051"),
        "여수EXPO" => Some("0053"),
        "여천" => Some("0139"),
        "오송" => Some("0297"),
        "울산(통도사)" => Some("0509"),
        "익산" => Some("0030"),
        "전주" => Some("0045"),
        "정읍" => Some("0033"),
        "진영" => Some("0056"),
        "진주" => Some("0063"),
        "창원" => Some("0057"),
        "창원중앙" => Some("0512"),
        "천안아산" => Some("0502"),
        "포항" => Some("0515"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Debug, Clone)]
    struct CapturedCall {
        endpoint: String,
        params: Vec<(String, String)>,
    }

    struct SequenceNetFunnelTransport {
        responses: RefCell<Vec<String>>,
        calls: RefCell<Vec<CapturedCall>>,
    }

    impl SequenceNetFunnelTransport {
        fn new(responses: Vec<&str>) -> Self {
            Self {
                responses: RefCell::new(responses.into_iter().map(str::to_string).collect()),
                calls: RefCell::new(Vec::new()),
            }
        }

        fn calls(&self) -> Vec<CapturedCall> {
            self.calls.borrow().clone()
        }
    }

    impl SrtNetFunnelTransport for SequenceNetFunnelTransport {
        fn get(&self, endpoint: &str, params: &[(String, String)]) -> Result<String, String> {
            self.calls.borrow_mut().push(CapturedCall {
                endpoint: endpoint.to_string(),
                params: params.to_vec(),
            });
            if self.responses.borrow().is_empty() {
                return Err("no response remaining".to_string());
            }
            Ok(self.responses.borrow_mut().remove(0))
        }
    }

    fn form_map(form: &[(String, String)]) -> HashMap<String, String> {
        form.iter().cloned().collect()
    }

    #[test]
    fn srt_login_form_membership_parity() {
        let form = form_map(&build_login_form("1234567890", "pw"));

        assert_eq!(form.get("auto"), Some(&"Y".to_string()));
        assert_eq!(form.get("check"), Some(&"Y".to_string()));
        assert_eq!(form.get("page"), Some(&"menu".to_string()));
        assert_eq!(form.get("deviceKey"), Some(&"-".to_string()));
        assert_eq!(form.get("customerYn"), Some(&"".to_string()));
        assert_eq!(
            form.get("login_referer"),
            Some(&SRT_MAIN_ENDPOINT.to_string())
        );
        assert_eq!(form.get("srchDvCd"), Some(&"1".to_string()));
        assert_eq!(form.get("srchDvNm"), Some(&"1234567890".to_string()));
        assert_eq!(form.get("hmpgPwdCphd"), Some(&"pw".to_string()));
    }

    #[test]
    fn srt_login_form_phone_parity_strips_hyphen() {
        let form = form_map(&build_login_form("010-1234-5678", "pw"));

        assert_eq!(form.get("srchDvCd"), Some(&"3".to_string()));
        assert_eq!(form.get("srchDvNm"), Some(&"01012345678".to_string()));
    }

    #[test]
    fn srt_search_form_includes_station_mapping_and_netfunnel_key() {
        let input = SrtSearchInput {
            departure: "수서".to_string(),
            arrival: "부산".to_string(),
            date: "20251225".to_string(),
            time: "120000".to_string(),
            passenger_count: 2,
        };

        let form = form_map(
            &build_search_form(&input, "NETFUNNEL-KEY-1").expect("search form should build"),
        );

        assert_eq!(form.get("chtnDvCd"), Some(&"1".to_string()));
        assert_eq!(form.get("dptDt"), Some(&"20251225".to_string()));
        assert_eq!(form.get("dptTm"), Some(&"120000".to_string()));
        assert_eq!(form.get("dptDt1"), Some(&"20251225".to_string()));
        assert_eq!(form.get("dptTm1"), Some(&"120000".to_string()));
        assert_eq!(form.get("dptRsStnCd"), Some(&"0551".to_string()));
        assert_eq!(form.get("arvRsStnCd"), Some(&"0020".to_string()));
        assert_eq!(form.get("stlbTrnClsfCd"), Some(&"05".to_string()));
        assert_eq!(form.get("trnGpCd"), Some(&"109".to_string()));
        assert_eq!(form.get("psgNum"), Some(&"2".to_string()));
        assert_eq!(form.get("seatAttCd"), Some(&"015".to_string()));
        assert_eq!(form.get("dlayTnumAplFlg"), Some(&"Y".to_string()));
        assert_eq!(
            form.get("netfunnelKey"),
            Some(&"NETFUNNEL-KEY-1".to_string())
        );
    }

    #[test]
    fn srt_invalid_station_returns_controlled_error() {
        let input = SrtSearchInput {
            departure: "서울".to_string(),
            arrival: "부산".to_string(),
            date: "20251225".to_string(),
            time: "120000".to_string(),
            passenger_count: 1,
        };

        let error = build_search_form(&input, "k").expect_err("invalid station should error");
        assert_eq!(
            error,
            SrtProviderError::InvalidStation {
                departure: "서울".to_string(),
                arrival: "부산".to_string(),
            }
        );
    }

    #[test]
    fn srt_netfunnel_param_shape_parity() {
        let start = form_map(&build_netfunnel_params(
            SrtNetFunnelStage::Start,
            1000,
            None,
        ));
        assert_eq!(start.get("opcode"), Some(&"5101".to_string()));
        assert_eq!(start.get("nfid"), Some(&"0".to_string()));
        assert_eq!(
            start.get("prefix"),
            Some(&"NetFunnel.gRtype=5101;".to_string())
        );
        assert_eq!(start.get("js"), Some(&"true".to_string()));
        assert_eq!(start.get("sid"), Some(&"service_1".to_string()));
        assert_eq!(start.get("aid"), Some(&"act_10".to_string()));
        assert_eq!(start.get("1000"), Some(&"".to_string()));

        let check = form_map(&build_netfunnel_params(
            SrtNetFunnelStage::Check,
            1001,
            Some("NF-KEY-1"),
        ));
        assert_eq!(check.get("opcode"), Some(&"5002".to_string()));
        assert_eq!(
            check.get("prefix"),
            Some(&"NetFunnel.gRtype=5002;".to_string())
        );
        assert_eq!(check.get("key"), Some(&"NF-KEY-1".to_string()));
        assert_eq!(check.get("ttl"), Some(&"1".to_string()));

        let complete = form_map(&build_netfunnel_params(
            SrtNetFunnelStage::Complete,
            1002,
            Some("NF-KEY-2"),
        ));
        assert_eq!(complete.get("opcode"), Some(&"5004".to_string()));
        assert_eq!(
            complete.get("prefix"),
            Some(&"NetFunnel.gRtype=5004;".to_string())
        );
        assert_eq!(complete.get("key"), Some(&"NF-KEY-2".to_string()));
    }

    #[test]
    fn srt_netfunnel_flow_retries_and_accepts_already_completed() {
        let transport = SequenceNetFunnelTransport::new(vec![
            "NetFunnel.gControl.result='200:201:key=NF-A&nwait=12&ip=10.10.0.1';",
            "NetFunnel.gControl.result='200:200:key=NF-B&nwait=0&ip=10.10.0.1';",
            "NetFunnel.gControl.result='200:502:key=NF-B&nwait=0&ip=10.10.0.1';",
        ]);

        let key = run_netfunnel(&transport, 2).expect("netfunnel should pass");
        assert_eq!(key, "NF-B");

        let calls = transport.calls();
        assert_eq!(calls.len(), 3);
        assert_eq!(
            calls[0].endpoint,
            format!("https://{SRT_NETFUNNEL_HOST}{SRT_NETFUNNEL_PATH}")
        );
        assert_eq!(calls[1].endpoint, "https://10.10.0.1/ts.wseq".to_string());
        assert_eq!(calls[2].endpoint, "https://10.10.0.1/ts.wseq".to_string());

        let call0 = form_map(&calls[0].params);
        assert_eq!(call0.get("opcode"), Some(&"5101".to_string()));
        let call1 = form_map(&calls[1].params);
        assert_eq!(call1.get("opcode"), Some(&"5002".to_string()));
        assert_eq!(call1.get("key"), Some(&"NF-A".to_string()));
        let call2 = form_map(&calls[2].params);
        assert_eq!(call2.get("opcode"), Some(&"5004".to_string()));
        assert_eq!(call2.get("key"), Some(&"NF-B".to_string()));
    }
}
