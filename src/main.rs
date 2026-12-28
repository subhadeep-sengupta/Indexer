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
        let get_transaction_response: RpcResponse<TransactionResult> = client
            .post(&rpc_url)
            .json(&get_transaction_body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        if let Some(meta) = &get_transaction_response.result.meta {
            let pre_token_balances = meta.pre_token_balances.as_deref().unwrap_or_default();
            let post_token_balances = meta.post_token_balances.as_deref().unwrap_or_default();

            let filtered_pre_balances = pre_token_balances.iter().filter(|b| b.mint == mint_addr);
            let filtered_post_balances = post_token_balances.iter().filter(|b| b.mint == mint_addr);

            for pre_balance in filtered_pre_balances {
                println!("{}", &pre_balance.account_index);
                println!("{:#?}", &pre_balance.ui_token_amount);
                println!("{}", &pre_balance.owner);
            }
            for post_balance in filtered_post_balances {
                println!("{}", &post_balance.account_index);
                println!("{:#?}", &post_balance.ui_token_amount);
                println!("{}", &post_balance.owner);
            }
        } else {
            continue;
        }
        // println!("{get_transaction_response:#?}");
    }

    Ok(())
}
