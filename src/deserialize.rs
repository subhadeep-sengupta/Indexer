#[derive(serde::Deserialize)]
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
