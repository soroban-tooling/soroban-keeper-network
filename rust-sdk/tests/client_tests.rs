use soroban_keeper_sdk::{
    decode_event, BatchTaskParams, KeeperClient, KeeperEvent, KeypairSigner, TaskRegisteredEvent,
    TaskType, TransactionSigner,
};
use soroban_sdk::xdr::ScVal;
use soroban_sdk::{
    testutils::{Address as _, Events as _},
    token, Address, Bytes, Env, IntoVal, Symbol, TryFromVal, Val, Vec,
};

struct CustomHsmSigner {
    addr: Address,
}

impl TransactionSigner for CustomHsmSigner {
    fn address(&self) -> Address {
        self.addr.clone()
    }

    fn sign_payload(
        &self,
        payload: &[u8],
    ) -> Result<soroban_sdk::Bytes, soroban_keeper_sdk::SignerError> {
        let mut bytes = Bytes::new(self.addr.env());
        for &b in payload {
            bytes.push_back(b);
        }
        Ok(bytes)
    }
}

#[test]
fn test_signer_abstraction() {
    let env = Env::default();
    let addr = Address::generate(&env);
    let signer = CustomHsmSigner { addr: addr.clone() };

    assert_eq!(signer.address(), addr);
    let payload = [1u8, 2, 3, 4];
    let sig = signer.sign_payload(&payload).unwrap();
    assert_eq!(sig.len(), 4);
}

#[test]
fn test_event_decoding() {
    let env = Env::default();
    let owner = Address::generate(&env);

    let event = TaskRegisteredEvent {
        task_id: 42,
        owner: owner.clone(),
        reward: 5_000_000,
        deadline: 1_700_000_000,
        condition: None,
    };

    assert_eq!(event.task_id, 42);
    assert_eq!(event.owner, owner);
    assert_eq!(event.reward, 5_000_000);
    assert_eq!(event.condition, None);
}

fn scvals_from_vec(env: &Env, values: &Vec<Val>) -> std::vec::Vec<ScVal> {
    values
        .iter()
        .map(|value| ScVal::try_from_val(env, &value).unwrap())
        .collect()
}

#[test]
fn test_decode_real_task_registered_events() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(keeper_registry::KeeperRegistry, ());
    let admin = Address::generate(&env);
    let token_contract = env.register_stellar_asset_contract_v2(admin.clone());
    let reward_token = token_contract.address();
    token::StellarAssetClient::new(&env, &reward_token).mint(&admin, &10_000_000);

    let raw = keeper_registry::KeeperRegistryClient::new(&env, &contract_id);
    raw.initialize(&admin, &reward_token, &300);
    let deadline = env.ledger().timestamp() + 3_600;
    let condition = Address::generate(&env);

    let task_id = raw.register_task(
        &admin,
        &TaskType::Liquidation,
        &Bytes::from_array(&env, &[1, 2, 3]),
        &1_000_000,
        &deadline,
        &18_000u32,
        &12u32,
        &None,
        &Some(condition.clone()),
    );
    let events = env.events().all();
    let event = events.get(events.len() - 1).unwrap();
    let topics = scvals_from_vec(&env, &event.1);
    let data = ScVal::try_from_val(&env, &event.2).unwrap();

    match decode_event(&env, &topics, &data).unwrap() {
        KeeperEvent::TaskRegistered(decoded) => {
            assert_eq!(decoded.task_id, task_id);
            assert_eq!(decoded.owner, admin);
            assert_eq!(decoded.reward, 1_000_000);
            assert_eq!(decoded.deadline, deadline);
            assert_eq!(decoded.condition, Some(condition));
        }
        other => panic!("unexpected event: {other:?}"),
    }

    let task_without_condition = raw.register_task(
        &admin,
        &TaskType::Liquidation,
        &Bytes::from_array(&env, &[4, 5, 6]),
        &1_000_000,
        &deadline,
        &18_000u32,
        &12u32,
        &None,
        &None,
    );
    let events = env.events().all();
    let event = events.get(events.len() - 1).unwrap();
    let topics = scvals_from_vec(&env, &event.1);
    let data = ScVal::try_from_val(&env, &event.2).unwrap();

    match decode_event(&env, &topics, &data).unwrap() {
        KeeperEvent::TaskRegistered(decoded) => {
            assert_eq!(decoded.task_id, task_without_condition);
            assert_eq!(decoded.condition, None);
        }
        other => panic!("unexpected event: {other:?}"),
    }

    let reg_topic: Val = Symbol::new(&env, "reg").into_val(&env);
    let task_topic: Val = Symbol::new(&env, "task").into_val(&env);
    let legacy_topics = [
        ScVal::try_from_val(&env, &reg_topic).unwrap(),
        ScVal::try_from_val(&env, &task_topic).unwrap(),
    ];
    let legacy_payload = (task_id, admin.clone(), 1_000_000i128, deadline);
    let legacy_val: Val = legacy_payload.into_val(&env);
    let legacy_data = ScVal::try_from_val(&env, &legacy_val).unwrap();
    match decode_event(&env, &legacy_topics, &legacy_data).unwrap() {
        KeeperEvent::TaskRegistered(decoded) => {
            assert_eq!(decoded.task_id, task_id);
            assert_eq!(decoded.owner, admin);
            assert_eq!(decoded.reward, 1_000_000);
            assert_eq!(decoded.deadline, deadline);
            assert_eq!(decoded.condition, None);
        }
        other => panic!("unexpected event: {other:?}"),
    }
}

#[test]
fn test_client_initialization_and_admin() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(keeper_registry::KeeperRegistry, ());
    let admin_addr = Address::generate(&env);
    let reward_token = Address::generate(&env);
    let signer = KeypairSigner::new(admin_addr.clone());

    let client = KeeperClient::new(&env, contract_id.clone(), &signer);

    // Initialize
    client
        .initialize(&reward_token, 300)
        .expect("Failed to initialize");

    // Pause & Unpause
    client.pause().expect("Failed to pause");
    client.unpause().expect("Failed to unpause");

    // Fee bps update
    client.set_fee_bps(500).expect("Failed to set fee bps");

    // Min reward
    client
        .set_min_reward(1000)
        .expect("Failed to set min reward");
}

#[test]
fn test_batch_operations_and_queries() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(keeper_registry::KeeperRegistry, ());
    let admin_addr = Address::generate(&env);
    let token_contract = env.register_stellar_asset_contract_v2(admin_addr.clone());
    let reward_token = token_contract.address();
    let signer = KeypairSigner::new(admin_addr.clone());

    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &reward_token);
    token_admin.mint(&admin_addr, &100_000_000);

    let client = KeeperClient::new(&env, contract_id.clone(), &signer);
    client
        .initialize(&reward_token, 300)
        .expect("Failed to initialize");

    let mut tasks = Vec::new(&env);
    tasks.push_back(BatchTaskParams {
        task_type: TaskType::Liquidation,
        calldata: Bytes::from_array(&env, &[1, 2, 3]),
        reward: 1_000_000,
        deadline: env.ledger().timestamp() + 100,
        ttl_ledgers: 25_000,
        lock_ledgers: 20,
        verifier: None,
        condition: None,
    });

    let task_ids = client
        .batch_register_tasks(tasks, 1_000_000)
        .expect("Failed to batch register");
    assert_eq!(task_ids.len(), 1);

    let retrieved = client.get_tasks(task_ids.clone());
    assert_eq!(retrieved.len(), 1);
    assert!(retrieved.get(0).unwrap().is_some());

    let range = client.get_tasks_range(1, 10);
    assert_eq!(range.len(), 10);
    assert!(range.get(0).unwrap().is_some());
}

#[soroban_sdk::contract]
struct MockReputationRegistry;
#[soroban_sdk::contractimpl]
impl MockReputationRegistry {
    pub fn keeper_reputation(_env: Env, _keeper: Address) -> u32 {
        95
    }
}

#[test]
fn test_reputation_view() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(MockReputationRegistry, ());
    let admin_addr = Address::generate(&env);
    let signer = KeypairSigner::new(admin_addr.clone());

    let client = KeeperClient::new(&env, contract_id, &signer);

    let keeper = Address::generate(&env);
    let reputation = client.keeper_reputation(&keeper);
    assert_eq!(reputation, 95);
}
