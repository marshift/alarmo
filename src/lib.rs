use reqwest::{
    blocking::{Client, multipart::Form},
    header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT},
};
use serde::Deserialize;
use std::error::Error;

const YALE_API_BASE_URL: &str = "https://mob.yalehomesystem.co.uk/yapi";
pub fn get_api_endpoint_url(route: &str) -> String {
    format!("{}{}", YALE_API_BASE_URL, route)
}

const RN_OAUTH_USER_AGENT: &str = "React Native OAuth2 Client v3.5.0";

// Hardcoded in the app's `index.android.bundle`, lol lmao
const YALE_BASIC_AUTH_TOKEN: &str = "VnVWWDZYVjlXSUNzVHJhcUVpdVNCUHBwZ3ZPakxUeXNsRU1LUHBjdTpkd3RPbE15WEtENUJ5ZW1GWHV0am55eGhrc0U3V0ZFY2p0dFcyOXRaSWNuWHlSWHFsWVBEZ1BSZE1xczF4R3VwVTlxa1o4UE5ubGlQanY5Z2hBZFFtMHpsM0h4V3dlS0ZBcGZzakpMcW1GMm1HR1lXRlpad01MRkw3MGR0bmNndQ==";

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct YaleAuthorization {
    access_token: String,
    expires_in: i32,
    token_type: String,
    scope: String,
    refresh_token: String,
}
pub fn get_authorization(
    username: &str,
    password: &str,
) -> Result<YaleAuthorization, Box<dyn Error>> {
    let client = Client::new();

    let params = [
        ("username", username),
        ("password", password),
        ("grant_type", "password"),
    ];

    let response: YaleAuthorization = client
        .post(get_api_endpoint_url("/o/token/"))
        .header(AUTHORIZATION, format!("Basic {}", YALE_BASIC_AUTH_TOKEN))
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(USER_AGENT, RN_OAUTH_USER_AGENT)
        .form(&params)
        .send()?
        .json()?;

    Ok(response)
}

pub enum AlarmMode {
    Arm,
    Disarm,
}
impl AlarmMode {
    fn as_str(&self) -> &'static str {
        match self {
            AlarmMode::Arm => "arm",
            AlarmMode::Disarm => "disarm",
        }
    }
}
pub fn set_alarm_mode(auth: &YaleAuthorization, mode: AlarmMode) -> Result<(), Box<dyn Error>> {
    let client = Client::new();

    let form = Form::new().text("area", "1").text("mode", mode.as_str());

    client
        .post(get_api_endpoint_url("/api/panel/mode/"))
        .header(
            AUTHORIZATION,
            format!("{} {}", auth.token_type, auth.access_token),
        )
        .header(CONTENT_TYPE, "multipart/form-data")
        .header(USER_AGENT, RN_OAUTH_USER_AGENT)
        .multipart(form)
        .send()?;

    Ok(())
}
