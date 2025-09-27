pub mod analyze {
    use crate::objects::poe2::{
        item_volume,
        Market,
        League
    };
    use std::collections::{
        HashMap,
        HashSet
    };

    #[derive(Debug, thiserror::Error)]
    pub enum MarketAnalysisError {
        #[error("Volumes must contain the same item types")]
        ItemsVolumeKeyMismatch,
    }
    pub fn average_ratio(lowest_volume: item_volume::U64, highest_volume: item_volume::U64) -> Result<item_volume::F64, MarketAnalysisError> {
        {
            let keys1: HashSet<_> = lowest_volume.keys().collect();
            let keys2: HashSet<_> = highest_volume.keys().collect();
            if keys1 != keys2 {
                return Err(MarketAnalysisError::ItemsVolumeKeyMismatch)
            }
        }
        let items: Vec<String> = lowest_volume.keys()
            .map(|key| key.to_string())
            .collect();
        let average_volume: item_volume::F64 = HashMap::from([
            (
                items[0].to_owned(),
                (lowest_volume.get(&items[0]).unwrap() + highest_volume.get(&items[0]).unwrap()) as f64 / 2.0
            ),
            (
                items[1].to_owned(),
                (lowest_volume.get(&items[1]).unwrap() + highest_volume.get(&items[1]).unwrap()) as f64 / 2.0
            )
        ]);
        Ok(average_volume)
    }

    pub fn get_trade(league: League, item1: String, item2: String, markets: &Vec<Market>) -> Option<&Market> {
        for market in markets {
            // [!] TODO: replace temporary implementation of this function
            if market.league == league.to_string() && market.market_id.contains(&item1) && market.market_id.contains(&item2) {
                return Some(&market);
            }
        }
        return None;
    }
}