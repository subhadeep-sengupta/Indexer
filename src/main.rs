use std::env;
mod deserialize;
use deserialize::*;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().expect(".env file not found");
    let rpc_url = env::var("RPC_HTTP_URL").expect("RPC URL can not be loaded");
    let mint_addr = env::var("BUIDL_MINT").expect("Mint address is not loaded");

    let client = reqwest::Client::new();
    let get_signature_for_address_body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getSignaturesForAddress",
        "params": [mint_addr, { "limit": 5}]
    });

    let resp: RpcResponse<Vec<SignatureInfo>> = client
        .post(&rpc_url)
        .json(&get_signature_for_address_body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let result = &resp.result;
    for sig in result {
        if sig.err.is_some() {
            continue;
        }
        let get_transaction_body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": [&sig.signature , {"encoding": "jsonParsed", "maxSupportedTransactionVersion": 0}]
        });
        let get_transaction_response: serde_json::Value = client
            .post(&rpc_url)
            .json(&get_transaction_body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        println!("{get_transaction_response:#?}");
    }
    println!("{get_signature_for_address_body:#?}");
    println!("{result:#?}");
    // println!("{resp:#?}");

    for sig in result {}

    Ok(())
}
