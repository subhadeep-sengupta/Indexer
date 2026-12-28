#[derive(serde::Deserialize, Debug)]
pub struct RpcResponse<T> {
    pub result: T,
}

#[derive(serde::Deserialize, Debug)]
pub struct SignatureInfo {
    pub signature: String,
    pub err: Option<serde_json::Value>,
    pub slot: u64,
    #[serde(rename = "blockTime")]
    pub block_time: Option<i64>,
}

#[derive(serde::Deserialize, Debug)]
pub struct TransactionResult {
    pub slot: u64,
    #[serde(rename = "blockTime")]
    pub block_time: Option<i64>,
    pub meta: Option<TransactionMeta>,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransactionMeta {
    pub pre_token_balances: Option<Vec<TokenBalance>>,
    pub post_token_balances: Option<Vec<TokenBalance>>,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TokenBalance {
    pub ui_token_amount: UiTokenAmount,
    pub account_index: u16,
    pub mint: String,
    pub owner: String,
    pub program_id: String,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UiTokenAmount {
    pub ui_amount: Option<f64>,
    pub decimals: u16,
    pub amount: Option<String>,
    pub ui_amount_string: Option<String>,
}
