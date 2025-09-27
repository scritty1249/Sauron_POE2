pub mod poe2 {
    use std::collections::HashSet;

    #[derive(Debug, strum_macros::Display, strum_macros::EnumString, strum_macros::VariantNames)]
    #[strum(serialize_all="lowercase")]
    pub enum Realms {
        Poe2, // we only care about poe2
        Xbox,
        Sony
    }
    #[derive(Debug, strum_macros::Display, strum_macros::EnumString)]
    pub enum League {
        #[strum(to_string = "Rise of the Abyssal")]
        RiseOfTheAbyssal,
        #[strum(to_string = "HC Rise of the Abyssal")]
        RiseOfTheAbyssalHardcore,
        #[strum(to_string = "Standard")]
        Standard
    }
    impl League {
        pub fn get_latest() -> League { // [!] needs to be updated manually regularly
            return League::RiseOfTheAbyssal;
        }
    }

    #[derive(Debug, strum_macros::Display, strum_macros::EnumString)]
    pub enum Endpoints {
        #[strum(serialize = "https://api.pathofexile.com/currency-exchange")]
        CurrencyExchange
    }

    pub mod item_volume { // pair of items, each key is a market currency
        pub type U64 = std::collections::HashMap<String, u64>;
        pub type F64 = std::collections::HashMap<String, f64>;
    }
    #[derive(serde::Serialize, serde::Deserialize, Debug)]
    pub struct Market {
        pub league: String,
        #[serde(deserialize_with="deserialize_market_id", serialize_with="serialize_market_id")]
        pub market_id: HashSet<String>, // Raw is: common currency code for each pair separated by a pipe. Example: "chaos|divine"
        pub volume_traded: item_volume::U64,
        pub lowest_stock: item_volume::U64,
        pub highest_stock: item_volume::U64,
        pub lowest_ratio: item_volume::U64,
        pub highest_ratio: item_volume::U64,
    }
    fn deserialize_market_id<'de, D>(deserializer: D) -> Result<HashSet<String>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let field: String = serde::Deserialize::deserialize(deserializer)?;
        let items: HashSet<String> = field.split("|").map(|s| s.to_string()).collect();
        Ok(items)
    }
    fn serialize_market_id<S>(value: &HashSet<String>, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        s.serialize_str(&value.to_owned().into_iter().collect::<Vec<String>>().join("|"))
    }

    #[derive(serde::Serialize, serde::Deserialize, Debug)]
    pub struct ExchangeMarkets {
        pub next_change_id: u64, // unix timestamp, truncated to the hour
        pub markets: Vec<Market>
    }
}

pub mod pushover {
    use urlencoding::encode;

    #[derive(Debug, strum_macros::Display, strum_macros::EnumString)]
    pub enum Endpoints {
        #[strum(serialize = "https://api.pushover.net/1/messages.json")]
        Message
    }

    #[derive(serde::Serialize, serde::Deserialize, Debug)]
    pub struct MessageParameters {
        pub user: String,
        pub message: String,
        pub sound: Option<String>,
        pub title: Option<String>
    }
    impl  MessageParameters {
        pub fn to_query_args(&self) -> String {
            return format!(
                "user={}&message={}{}{}",
                encode(&self.user),
                encode(&self.message),
                if self.sound.is_none() { "" }
                else { &format!("&sound={}", encode(self.sound.as_ref().unwrap())) },
                if self.title.is_none() { "" }
                else { &format!("&title={}", encode(self.title.as_ref().unwrap())) },
            );
        }
    }
}

pub mod config {
    #[derive(Debug, serde::Deserialize, serde::Serialize)]
    #[serde(rename_all = "lowercase")]
    pub enum AccessToken {
        Token(String)
    }
    #[derive(Debug, serde::Deserialize)]
    pub struct Settings {
        #[serde(rename(deserialize = "push-target-user"))]
        pub user: String,
        #[serde(rename(deserialize = "push-notif-sound"))]
        pub sound: Option<String>
    }

    #[derive(serde::Deserialize, Debug)]
    pub struct Configuration {
        poe2: AccessToken,
        pushover: AccessToken,
        settings: Settings
    }
    impl Configuration {
        pub fn poe2_token(&self) -> &AccessToken {
            return &self.poe2;
        }
        pub fn push_token(&self) -> &AccessToken {
            return &self.pushover;
        }
        pub fn settings(&self) -> &Settings {
            return &self.settings;
        }
    }

    pub fn read_cfg<P: AsRef<std::path::Path>>(path: P) -> Result<Configuration, Box<dyn std::error::Error>> {
        let file: std::fs::File = std::fs::File::open(path.as_ref())?;
        let config: Configuration = serde_json::from_reader(file)?;
        Ok(config)
    }
}