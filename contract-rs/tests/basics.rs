use near_api::{Account, RPCEndpoint};
use near_crypto::{KeyType, SecretKey};
use near_sandbox::FetchData;
use near_sdk::base64::engine::general_purpose;
use near_sdk::base64::Engine;
use near_sdk::serde_json::json;
use near_sdk::{borsh, AccountId, Gas, NearToken};
use std::{any::type_name, path::Path};

fn type_of<T>(_: T) -> &'static str {
    type_name::<T>()
}

#[tokio::test]
async fn create_account() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;

    let alice_account_id: AccountId = "alice.test.sandbox".parse().unwrap();
    sandbox
        .create_account(alice_account_id.clone())
        .initial_balance(NearToken::from_near(1))
        .send()
        .await?;
    let alice_account = Account(alice_account_id.clone());

    println!("alice_account: {:#?}", alice_account);
    // alice_account: Account(
    //     AccountId(
    //       "alice.test.sandbox",
    //   ),
    // )

    assert_eq!(alice_account.account_id(), &alice_account_id);

    Ok(())
}

#[tokio::test]
async fn create_account_using_secret_key() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let account_id: AccountId = "test.sandbox".parse().unwrap();
    let secret_key = SecretKey::from_random(KeyType::ED25519);

    sandbox
        .create_account(account_id.clone())
        .public_key(secret_key.public_key().to_string())
        .initial_balance(NearToken::from_near(1))
        .send()
        .await?;
    let account = Account(account_id.clone());

    println!("account: {:#?}", account);
    // account: Account(
    //     AccountId(
    //         "test.sandbox",
    //     ),
    // )

    assert_eq!(account.account_id(), &account_id);

    Ok(())
}

#[tokio::test]
async fn create_account_from_file() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let signer = near_crypto::InMemorySigner::from_file(Path::new("./tests/credentials.json"))
        .map_err(|err| anyhow::Error::new(err))
        .unwrap();
    let account_id = signer.get_account_id();
    let secret_key = match signer {
        near_crypto::Signer::Empty(_) => panic!("Empty signer"),
        near_crypto::Signer::InMemory(signer) => signer.secret_key,
    };

    sandbox
        .create_account(account_id.clone())
        .public_key(secret_key.public_key().to_string())
        .initial_balance(NearToken::from_near(1))
        .send()
        .await?;
    let account = Account(account_id.clone());

    println!("account: {:#?}", account);
    // account: Account(
    //     AccountId(
    //         "test-ac-1719933221123-3.testnet",
    //     ),
    // )

    assert_eq!(account.account_id(), &account_id);

    Ok(())
}

#[tokio::test]
async fn compile_wasm_file() -> Result<(), Box<dyn std::error::Error>> {
    let compiling_wasm_result = cargo_near_build::build_with_cli(Default::default());
    assert!(compiling_wasm_result.is_ok());

    let _contract_wasm = std::fs::read(compiling_wasm_result.unwrap())
        .expect("Could not process WASM file after compiling");

    Ok(())
}

#[tokio::test]
async fn load_wasm_from_file() -> Result<(), Box<dyn std::error::Error>> {
    let artifact_path = "target/near/hello_rs.wasm";

    let reading_file_result = std::fs::read(artifact_path);

    assert!(reading_file_result.is_ok());

    let _contract_wasm = reading_file_result
        .expect(format!("Could not read WASM file from {}", artifact_path).as_str());

    Ok(())
}

#[tokio::test]
async fn deploy_to_account() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);

    let contract_wasm_path = cargo_near_build::build_with_cli(Default::default())?;
    let contract_wasm = std::fs::read(contract_wasm_path)?;

    let contract_account_id: AccountId = "contract.sandbox".parse().unwrap();
    sandbox
        .create_account(contract_account_id.clone())
        .initial_balance(NearToken::from_near(10))
        .send()
        .await?;
    let contract = Account(contract_account_id).as_contract();

    // Initialize signer for the contract deployment
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY
            .parse()
            .unwrap(),
    )?;

    // Deploy the contract
    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(contract_wasm)
        .without_init_call()
        .with_signer(signer.clone())
        .send_to(&sandbox_network)
        .await?
        .assert_success();

    println!("contract: {:#?}", contract);
    // contract: Contract(
    //     AccountId(
    //         "contract.sandbox",
    //     ),
    // )

    assert_eq!(type_of(contract), "near_api::contract::Contract");

    Ok(())
}

#[tokio::test]
async fn get_account_balance() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);

    let alice_account_id: AccountId = "alice.test.sandbox".parse().unwrap();
    sandbox
        .create_account(alice_account_id.clone())
        .initial_balance(NearToken::from_near(1))
        .send()
        .await?;
    let alice_account = Account(alice_account_id.clone());

    let account_near_balance = alice_account
        .tokens()
        .near_balance()
        .fetch_from(&sandbox_network)
        .await
        .expect("Account has to have some balance");

    println!("account_near_balance: {:#?}", account_near_balance);
    // account_near_balance: UserBalance {
    //     total: NearToken {
    //         inner: 1000000000000000000000000,
    //     },
    //     storage_locked: NearToken {
    //         inner: 1820000000000000000000,
    //     },
    //     storage_usage: 182,
    //     locked: NearToken {
    //         inner: 0,
    //     },
    // }

    assert_eq!(account_near_balance.total, NearToken::from_near(1));

    Ok(())
}

#[tokio::test]
async fn call_transaction() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);

    let contract_wasm_path = cargo_near_build::build_with_cli(
        cargo_near_build::BuildOpts::builder()
            .manifest_path("./tests/contracts/ft/Cargo.toml")
            .build(),
    )?;
    let contract_wasm = std::fs::read(contract_wasm_path)?;

    let contract_account_id: AccountId = "contract.sandbox".parse().unwrap();
    sandbox
        .create_account(contract_account_id.clone())
        .initial_balance(NearToken::from_near(10))
        .send()
        .await?;
    let contract = Account(contract_account_id).as_contract();

    // Initialize signer for the contract deployment
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY
            .parse()
            .unwrap(),
    )?;

    // Deploy the contract
    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(contract_wasm)
        .without_init_call()
        .with_signer(signer.clone())
        .send_to(&sandbox_network)
        .await?
        .assert_success();

    let initialize_result = contract
        .call_function("new_default_meta", json!({"owner_id": contract.account_id().clone(), "name": "token", "symbol": "tt", "total_supply": "1000000000000000000000000" }))
        .transaction()
        .gas(Gas::from_tgas(100))
        .with_signer(contract.account_id().clone(), signer.clone())
        .send_to(&sandbox_network)
        .await?;

    println!("initialize_result: {:#?}", initialize_result);
    // initialize_result: ExecutionFinalResult {
    //   total_gas_burnt: NearGas {
    //       inner: 2422860822219,
    //   },
    //   transaction: SignedTransaction {
    //   ...

    initialize_result.assert_success();

    Ok(())
}

#[tokio::test]
async fn view_transaction() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);

    let contract_wasm_path = cargo_near_build::build_with_cli(
        cargo_near_build::BuildOpts::builder()
            .manifest_path("./tests/contracts/ft/Cargo.toml")
            .build(),
    )?;
    let contract_wasm = std::fs::read(contract_wasm_path)?;

    let contract_account_id: AccountId = "contract.sandbox".parse().unwrap();
    sandbox
        .create_account(contract_account_id.clone())
        .initial_balance(NearToken::from_near(10))
        .send()
        .await?;
    let contract = Account(contract_account_id).as_contract();

    // Initialize signer for the contract deployment
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY
            .parse()
            .unwrap(),
    )?;

    // Deploy the contract
    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(contract_wasm)
        .without_init_call()
        .with_signer(signer.clone())
        .send_to(&sandbox_network)
        .await?
        .assert_success();

    contract
      .call_function("new_default_meta", json!({"owner_id": contract.account_id().clone(), "name": "token", "symbol": "tt", "total_supply": "1000000000000000000000000" }))
      .transaction()
      .gas(Gas::from_tgas(100))
      .with_signer(contract.account_id().clone(), signer.clone())
      .send_to(&sandbox_network)
      .await?
      .assert_success();

    let account_balance: NearToken = contract
        .call_function(
            "ft_balance_of",
            json!({"account_id": contract.account_id().clone()}),
        )
        .read_only()
        .fetch_from(&sandbox_network)
        .await?
        .data;

    println!("account_balance: {:#?}", account_balance);
    // account_balance: NearToken {
    //     inner: 1000000000000000000000000,
    // }

    assert!(account_balance.eq(&NearToken::from_near(1)));

    Ok(())
}

#[tokio::test]
async fn patch_state() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);

    let contract_wasm_path = cargo_near_build::build_with_cli(Default::default())?;
    let contract_wasm = std::fs::read(contract_wasm_path)?;

    let contract_account_id: AccountId = "contract.sandbox".parse().unwrap();
    sandbox
        .create_account(contract_account_id.clone())
        .initial_balance(NearToken::from_near(10))
        .send()
        .await?;
    let contract = Account(contract_account_id).as_contract();

    // Initialize signer for the contract deployment
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY
            .parse()
            .unwrap(),
    )?;

    // Deploy the contract
    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(contract_wasm)
        .without_init_call()
        .with_signer(signer.clone())
        .send_to(&sandbox_network)
        .await?
        .assert_success();

    let new_greeting = "Howdy";

    let state_key = general_purpose::STANDARD.encode("STATE");
    let state_value =
        general_purpose::STANDARD.encode(borsh::to_vec(new_greeting.as_bytes()).unwrap());

    let patch_state_result = sandbox
        .patch_state(contract.account_id().clone())
        .storage(state_key, state_value)
        .send()
        .await?;
    println!("patch_state_result: {:#?}", patch_state_result);

    let current_greeting: String = contract
        .call_function("get_greeting", json!({}))
        .read_only()
        .fetch_from(&sandbox_network)
        .await?
        .data;

    println!("current_greeting: {:#?}", current_greeting);
    // current_greeting: "Howdy"

    assert_eq!(current_greeting, new_greeting);

    Ok(())
}

#[tokio::test]
async fn time_travel() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);

    let contract_wasm_path = cargo_near_build::build_with_cli(
        cargo_near_build::BuildOpts::builder()
            .manifest_path("./tests/contracts/simple-contract/Cargo.toml")
            .build(),
    )?;
    let contract_wasm = std::fs::read(contract_wasm_path)?;

    let contract_account_id: AccountId = "contract.sandbox".parse().unwrap();
    sandbox
        .create_account(contract_account_id.clone())
        .initial_balance(NearToken::from_near(10))
        .send()
        .await?;
    let contract = Account(contract_account_id).as_contract();

    // Initialize signer for the contract deployment
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY
            .parse()
            .unwrap(),
    )?;

    // Deploy the contract
    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(contract_wasm)
        .without_init_call()
        .with_signer(signer.clone())
        .send_to(&sandbox_network)
        .await?
        .assert_success();

    let height = near_api::Chain::block_number()
        .fetch_from(&sandbox_network)
        .await
        .unwrap();

    println!("BlockInfo pre-fast_forward {:#?}", height);

    // Call into fast_forward. This will take a bit of time to invoke, but is
    // faster than manually waiting for the same amounts of blocks to be produced
    sandbox.fast_forward(1000).await.unwrap();

    let new_height = near_api::Chain::block_number()
        .fetch_from(&sandbox_network)
        .await
        .unwrap();

    println!("BlockInfo post-fast_forward {:#?}", new_height);

    assert!(
        new_height >= height + 1000,
        "expected new height({}) to be at least 1000 blocks higher than the original height({})",
        new_height,
        height
    );

    Ok(())
}

#[tokio::test]
async fn use_testnet() -> Result<(), Box<dyn std::error::Error>> {
    let testnet_network = near_api::NetworkConfig::testnet();

    let account_id: AccountId = "test-ac-1719933221123-3.testnet".parse().unwrap();
    let secret_key: near_api::SecretKey = "ed25519:5QEPBcxrYJroypA4zFCofGR2VxXwyHuc6it7hzX3Er6uYfSJyR4ppq7cZ9MBUqErJG6xzHvqtB5TCTo5b2X1Uoze".parse().unwrap();

    let signer = near_api::Signer::from_secret_key(secret_key)?;

    let hello_near_contract = Account("hello.near-examples.testnet".parse().unwrap()).as_contract();

    let current_greeting_on_testnet: String = hello_near_contract
        .call_function("get_greeting", json!({}))
        .read_only()
        .fetch_from(&testnet_network)
        .await?
        .data;

    println!(
        "current_greeting_on_testnet: {:#?}",
        current_greeting_on_testnet
    );
    // current_greeting_on_testnet: "defi is cool"

    let new_greeting = format!("{current_greeting_on_testnet} updated");
    let _ = hello_near_contract
        .call_function("set_greeting", json!({"greeting": new_greeting}))
        .transaction()
        .max_gas()
        .with_signer(account_id, signer.clone())
        .send_to(&testnet_network)
        .await?
        .assert_success();
    let updated_greeting_on_testnet: String = hello_near_contract
        .call_function("get_greeting", json!({}))
        .read_only()
        .fetch_from(&testnet_network)
        .await?
        .data;

    println!(
        "updated_greeting_on_testnet: {:#?}",
        updated_greeting_on_testnet
    );
    assert_eq!(updated_greeting_on_testnet, new_greeting);

    Ok(())
}

#[tokio::test]
async fn spoon_contract() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let sandbox_network =
        near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);
    let testnet_network = near_api::NetworkConfig::testnet();

    let hello_near_contract = Account("hello.near-examples.testnet".parse().unwrap()).as_contract();

    sandbox
        .patch_state(hello_near_contract.account_id().clone())
        .fetch_from(RPCEndpoint::testnet().url, FetchData::ALL)
        .await
        .unwrap()
        .initial_balance(NearToken::from_near(666))
        .send()
        .await
        .unwrap();

    let greeting_from_testnet: String = hello_near_contract
        .call_function("get_greeting", json!({}))
        .read_only()
        .fetch_from(&testnet_network)
        .await?
        .data;
    let greeting: String = hello_near_contract
        .call_function("get_greeting", json!({}))
        .read_only()
        .fetch_from(&sandbox_network)
        .await?
        .data;

    assert_eq!(greeting_from_testnet, greeting);

    Ok(())
}
