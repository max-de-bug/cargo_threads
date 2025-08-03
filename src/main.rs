use std::thread;
use serde_json::json;
use std::error::Error;
use std::io::{self, Write};

fn get_contract_address() -> String {
    print!("Enter the contract address: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let contract_address = input.trim().to_string();

    if contract_address.is_empty() {
        println!("Contract address cannot be empty");
        std::process::exit(1);
    }
    
    println!("You entered: {}", contract_address);
    contract_address
}

fn fetch_account_info(contract_address: &str) {
    let rpc_url = "https://api.mainnet-beta.solana.com";
    let client = Client::new(rpc_url.to_string());
    
    match client.get_account_info(contract_address) {
        Ok(account_info) => {
            println!("Account info: {:?}", account_info);
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }
}

fn main() {
    let contract_address = get_contract_address();
    fetch_account_info(&contract_address);
}
