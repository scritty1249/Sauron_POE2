use reqwest::{
    blocking::{
        Client,
        Response
    },
    header::USER_AGENT
};
use crate::objects::poe2::{
    ExchangeMarkets,
    Endpoints as poe2_endpoints,
    Realms
};

use crate::objects::pushover::{
    Endpoints as pushover_endpoints,
    MessageParameters
};

pub fn get_cxdata(access_token: &str, timestamp: &u64) -> Result<ExchangeMarkets, Box<dyn std::error::Error>> {
    let url: String = format!("{}/{}/{}", poe2_endpoints::CurrencyExchange, Realms::Poe2, timestamp.to_string());

    // Send request, process response
    let client: Client = Client::new();
    let response: Response = client
        .get(url)
        .bearer_auth(&access_token)
        .header(USER_AGENT, "OAuth sauron/0.1.0 (contact: kyle@bastionofsight.com)")
        .send()
        .unwrap();
    let response: Response = response.error_for_status()?;
    let resp: ExchangeMarkets = response.json()?;
    Ok(resp)
}

pub fn send_push_notif(access_token: &str, payload: MessageParameters) -> Result<(), Box<dyn std::error::Error>> {
    let url: String = format!("{}?{}&token={}", pushover_endpoints::Message.to_string(), payload.to_query_args(), access_token);
    let client: Client = Client::new();
    let response: Response = client
        .post(url)
        .send()
        .unwrap();
    response.error_for_status()?;
    Ok(())
}