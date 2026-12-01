use serde::{Deserialize, Serialize};

use crate::margin::MarginFunction;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FuturePosition {
    pub break_even_price: String,
    pub cumulative_funding_payment: String,
    pub entry_price: String,
    pub est_liquidation_price: String,
    pub imf: String,
    pub imf_function: MarginFunction,
    pub mark_price: String,
    pub mmf: String,
    pub mmf_function: MarginFunction,
    pub net_cost: String,
    pub net_exposure_notional: String,
    pub net_exposure_quantity: String,
    pub net_quantity: String,
    pub pnl_realized: String,
    pub pnl_unrealized: String,
    pub position_id: String,
    pub subaccount_id: Option<u64>,
    pub symbol: String,
    pub user_id: u64,
}

#[cfg(test)]
mod tests {
    use super::FuturePosition;
    use serde_json::json;

    #[test]
    fn parses_position_responses_with_and_without_legacy_interest() {
        let margin = json!({ "base": "0.02", "factor": "0", "type": "sqrt" });
        let current = json!({
            "breakEvenPrice": "60000",
            "cumulativeFundingPayment": "0",
            "entryPrice": "60000",
            "estLiquidationPrice": "55000",
            "imf": "0.02",
            "imfFunction": margin,
            "markPrice": "60100",
            "mmf": "0.01",
            "mmfFunction": margin,
            "netCost": "6000",
            "netExposureNotional": "6010",
            "netExposureQuantity": "0.1",
            "netQuantity": "0.1",
            "pnlRealized": "0",
            "pnlUnrealized": "10",
            "positionId": "1",
            "symbol": "BTC_USDC_PERP",
            "userId": 1
        });
        let mut legacy = current.clone();
        legacy["cumulativeInterest"] = json!("0");

        for payload in [current, legacy] {
            let positions: Vec<FuturePosition> = serde_json::from_value(json!([payload])).unwrap();
            assert_eq!(positions.len(), 1);
            assert_eq!(positions[0].symbol, "BTC_USDC_PERP");
            assert_eq!(positions[0].net_quantity, "0.1");
            assert_eq!(positions[0].entry_price, "60000");
        }
    }
}
