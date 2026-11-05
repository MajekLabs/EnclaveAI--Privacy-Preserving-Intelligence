//! AuraNode Pool Contract
//! Handles node registration, collateral staking, task escrow, bounty distribution,
//! automatic slashing with treasury custody, operator unstaking, and client task cancellation.
//! Uses CAP-0078 precise TTL controls for storage rent and CAP-0082 checked arithmetic.

#![cfg_attr(target_family = "wasm", no_std)]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token, Address, BytesN, Env,
};

// ── Storage key types ─────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    Treasury,
    VerifierContract,
    MinStake,
    NodeCount,
    Node(u32),
    TaskCount,
    Task(u64),
    NodeTask(u32),   // active task assigned to node
}

// ── Domain types ─────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub struct NodeInfo {
    pub operator:        Address,
    pub attestation_key: BytesN<32>,  // SGX report public key
    pub stake:           i128,
    pub token:           Address,     // staked collateral token address
    pub active:          bool,
    pub slashed:         bool,
    pub tasks_completed: u64,
    pub tasks_failed:    u64,
    pub registered_at:   u64,
}

#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub client:       Address,
    pub node_id:      u32,
    pub payload_hash: BytesN<32>,  // SHA-256 of encrypted payload
    pub bounty:       i128,
    pub token:        Address,
    pub status:       TaskStatus,
    pub created_at:   u64,
    pub proof_hash:   BytesN<32>,  // filled on completion
}

#[contracttype]
#[derive(Clone, PartialEq, Debug)]
pub enum TaskStatus {
    Pending,
    Assigned,
    Completed,
    Failed,
    Disputed,
}

// TTL constants (ledgers). ~5s/ledger on Stellar.
const TASK_TTL_LEDGERS:     u32 = 17_280;  // ~24 hours
const NODE_TTL_LEDGERS:     u32 = 518_400; // ~30 days
const INSTANCE_TTL_LEDGERS: u32 = 518_400;

const SLASH_BPS: i128 = 2_000; // 20% slash on failure
const BPS_DENOM: i128 = 10_000;

#[contract]
pub struct AuraNodePool;

#[contractimpl]
impl AuraNodePool {
    // ── Initialisation ────────────────────────────────────────────────────

    pub fn initialize(env: Env, admin: Address, verifier: Address, min_stake: i128) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Treasury, &admin); // default treasury to admin
        env.storage().instance().set(&DataKey::VerifierContract, &verifier);
        env.storage().instance().set(&DataKey::MinStake, &min_stake);
        env.storage().instance().set(&DataKey::NodeCount, &0u32);
        env.storage().instance().set(&DataKey::TaskCount, &0u64);

        // CAP-0078: set precise TTL on instance storage
        env.storage().instance().extend_ttl(INSTANCE_TTL_LEDGERS, INSTANCE_TTL_LEDGERS);
    }

    /// Update treasury address where slashed collateral is deposited.
    pub fn set_treasury(env: Env, admin: Address, treasury: Address) {
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if admin != stored_admin {
            panic!("unauthorized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Treasury, &treasury);
        env.storage().instance().extend_ttl(INSTANCE_TTL_LEDGERS, INSTANCE_TTL_LEDGERS);
    }

    // ── Node registration & staking ───────────────────────────────────────

    /// Register a compute node by staking collateral.
    pub fn register_node(
        env:             Env,
        operator:        Address,
        attestation_key: BytesN<32>,
        stake_amount:    i128,
        token:           Address,
    ) -> u32 {
        operator.require_auth();

        let min_stake: i128 = env.storage().instance().get(&DataKey::MinStake).unwrap();
        if stake_amount < min_stake {
            panic!("stake below minimum");
        }

        // Transfer stake into contract escrow
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&operator, &env.current_contract_address(), &stake_amount);

        let node_id: u32 = env.storage().instance().get(&DataKey::NodeCount).unwrap();

        let node = NodeInfo {
            operator:        operator.clone(),
            attestation_key,
            stake:           stake_amount,
            token:           token.clone(),
            active:          true,
            slashed:         false,
            tasks_completed: 0,
            tasks_failed:    0,
            registered_at:   env.ledger().timestamp(),
        };

        // CAP-0078: per-node persistent storage with explicit TTL
        env.storage().persistent().set(&DataKey::Node(node_id), &node);
        env.storage().persistent().extend_ttl(
            &DataKey::Node(node_id),
            NODE_TTL_LEDGERS,
            NODE_TTL_LEDGERS,
        );

        env.storage().instance().set(&DataKey::NodeCount, &(node_id + 1));
        env.storage().instance().extend_ttl(INSTANCE_TTL_LEDGERS, INSTANCE_TTL_LEDGERS);

        env.events().publish(
            (symbol_short!("node_reg"), operator),
            node_id,
        );

        node_id
    }

    /// Unstake a portion of collateral. Node operator must authenticate.
    pub fn unstake(env: Env, node_id: u32, amount: i128) {
        if amount <= 0 {
            panic!("invalid unstake amount");
        }

        let mut node: NodeInfo = env
            .storage()
            .persistent()
            .get(&DataKey::Node(node_id))
            .expect("node not found");

        node.operator.require_auth();

        if amount > node.stake {
            panic!("amount exceeds stake");
        }

        let min_stake: i128 = env.storage().instance().get(&DataKey::MinStake).unwrap();
        node.stake = node.stake.checked_sub(amount).expect("underflow");
        if node.stake < min_stake {
            node.active = false;
        }

        let token_client = token::Client::new(&env, &node.token);
        token_client.transfer(
            &env.current_contract_address(),
            &node.operator,
            &amount,
        );

        env.storage().persistent().set(&DataKey::Node(node_id), &node);
        env.storage().persistent().extend_ttl(
            &DataKey::Node(node_id),
            NODE_TTL_LEDGERS,
            NODE_TTL_LEDGERS,
        );

        env.events().publish(
            (symbol_short!("unstaked"), node.operator),
            (node_id, amount),
        );
    }

    /// Deregister a node entirely, withdraw all remaining stake, and deactivate.
    pub fn deregister_node(env: Env, node_id: u32) {
        let mut node: NodeInfo = env
            .storage()
            .persistent()
            .get(&DataKey::Node(node_id))
            .expect("node not found");

        node.operator.require_auth();

        let refund = node.stake;
        node.stake = 0;
        node.active = false;

        if refund > 0 {
            let token_client = token::Client::new(&env, &node.token);
            token_client.transfer(
                &env.current_contract_address(),
                &node.operator,
                &refund,
            );
        }

        env.storage().persistent().set(&DataKey::Node(node_id), &node);
        env.storage().persistent().extend_ttl(
            &DataKey::Node(node_id),
            NODE_TTL_LEDGERS,
            NODE_TTL_LEDGERS,
        );

        env.events().publish(
            (symbol_short!("dereg"), node.operator),
            (node_id, refund),
        );
    }

    // ── Task lifecycle ────────────────────────────────────────────────────

    /// Client submits an inference task with bounty in escrow.
    pub fn submit_task(
        env:          Env,
        client:       Address,
        node_id:      u32,
        payload_hash: BytesN<32>,
        bounty:       i128,
        token:        Address,
    ) -> u64 {
        client.require_auth();

        let node: NodeInfo = env
            .storage()
            .persistent()
            .get(&DataKey::Node(node_id))
            .expect("node not found");

        if !node.active || node.slashed {
            panic!("node unavailable");
        }

        // Lock bounty in contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&client, &env.current_contract_address(), &bounty);

        let task_id: u64 = env.storage().instance().get(&DataKey::TaskCount).unwrap();

        let task = Task {
            client:       client.clone(),
            node_id,
            payload_hash,
            bounty,
            token,
            status:       TaskStatus::Assigned,
            created_at:   env.ledger().timestamp(),
            proof_hash:   BytesN::from_array(&env, &[0u8; 32]),
        };

        // CAP-0078: temporary storage for active tasks — auto-purged after TTL
        env.storage().temporary().set(&DataKey::Task(task_id), &task);
        env.storage().temporary().extend_ttl(
            &DataKey::Task(task_id),
            TASK_TTL_LEDGERS,
            TASK_TTL_LEDGERS,
        );

        env.storage().instance().set(&DataKey::TaskCount, &(task_id + 1));
        env.storage().instance().extend_ttl(INSTANCE_TTL_LEDGERS, INSTANCE_TTL_LEDGERS);

        env.events().publish(
            (symbol_short!("task_sub"), client),
            (task_id, node_id),
        );

        task_id
    }

    /// Client cancels a task if node has timed out or failed to execute, refunding bounty.
    pub fn cancel_task(env: Env, task_id: u64) {
        let mut task: Task = env
            .storage()
            .temporary()
            .get(&DataKey::Task(task_id))
            .expect("task not found");

        task.client.require_auth();

        if task.status != TaskStatus::Assigned {
            panic!("task not in cancellable state");
        }

        task.status = TaskStatus::Failed;

        // Refund bounty to client
        let token_client = token::Client::new(&env, &task.token);
        token_client.transfer(
            &env.current_contract_address(),
            &task.client,
            &task.bounty,
        );

        env.storage().temporary().set(&DataKey::Task(task_id), &task);
        env.storage().temporary().extend_ttl(
            &DataKey::Task(task_id),
            TASK_TTL_LEDGERS,
            TASK_TTL_LEDGERS,
        );

        env.events().publish(
            (symbol_short!("task_canc"), task.client),
            task_id,
        );
    }

    /// Called by the verifier contract after successful ZK proof verification.
    /// Releases bounty to node operator.
    pub fn complete_task(
        env:        Env,
        task_id:    u64,
        proof_hash: BytesN<32>,
    ) {
        // Only the registered verifier contract may call this
        let verifier: Address = env
            .storage()
            .instance()
            .get(&DataKey::VerifierContract)
            .unwrap();
        verifier.require_auth();

        let mut task: Task = env
            .storage()
            .temporary()
            .get(&DataKey::Task(task_id))
            .expect("task not found");

        if task.status != TaskStatus::Assigned {
            panic!("task not in assigned state");
        }

        let mut node: NodeInfo = env
            .storage()
            .persistent()
            .get(&DataKey::Node(task.node_id))
            .unwrap();

        task.status     = TaskStatus::Completed;
        task.proof_hash = proof_hash;

        // CAP-0082: checked arithmetic for reward calculation
        node.tasks_completed = node.tasks_completed.checked_add(1).expect("overflow");

        // Pay bounty to operator
        let token_client = token::Client::new(&env, &task.token);
        token_client.transfer(
            &env.current_contract_address(),
            &node.operator,
            &task.bounty,
        );

        env.storage().temporary().set(&DataKey::Task(task_id), &task);
        env.storage().persistent().set(&DataKey::Node(task.node_id), &node);
        env.storage().persistent().extend_ttl(
            &DataKey::Node(task.node_id),
            NODE_TTL_LEDGERS,
            NODE_TTL_LEDGERS,
        );

        env.events().publish(
            (symbol_short!("task_ok"), task.node_id),
            task_id,
        );
    }

    /// Slash a node that submitted an invalid proof. Called by verifier on failure.
    /// Deducts 20% collateral and transfers it directly to protocol treasury.
    pub fn slash_node(env: Env, task_id: u64) {
        let verifier: Address = env
            .storage()
            .instance()
            .get(&DataKey::VerifierContract)
            .unwrap();
        verifier.require_auth();

        let mut task: Task = env
            .storage()
            .temporary()
            .get(&DataKey::Task(task_id))
            .expect("task not found");

        if task.status != TaskStatus::Assigned {
            panic!("task not slashable");
        }

        let mut node: NodeInfo = env
            .storage()
            .persistent()
            .get(&DataKey::Node(task.node_id))
            .unwrap();

        // CAP-0082: checked arithmetic for slash amount
        let slash_amount = node
            .stake
            .checked_mul(SLASH_BPS)
            .expect("overflow")
            .checked_div(BPS_DENOM)
            .expect("div zero");

        node.stake = node.stake.checked_sub(slash_amount).expect("underflow");
        node.tasks_failed = node.tasks_failed.checked_add(1).expect("overflow");

        // Deactivate node if stake falls below minimum
        let min_stake: i128 = env.storage().instance().get(&DataKey::MinStake).unwrap();
        if node.stake < min_stake {
            node.active  = false;
            node.slashed = true;
        }

        task.status = TaskStatus::Failed;

        // Custody transfer: transfer slashed collateral to protocol treasury
        let treasury: Address = env
            .storage()
            .instance()
            .get(&DataKey::Treasury)
            .unwrap_or_else(|| env.storage().instance().get(&DataKey::Admin).unwrap());

        let node_token_client = token::Client::new(&env, &node.token);
        node_token_client.transfer(
            &env.current_contract_address(),
            &treasury,
            &slash_amount,
        );

        // Refund task bounty back to client
        let task_token_client = token::Client::new(&env, &task.token);
        task_token_client.transfer(
            &env.current_contract_address(),
            &task.client,
            &task.bounty,
        );

        env.storage().temporary().set(&DataKey::Task(task_id), &task);
        env.storage().persistent().set(&DataKey::Node(task.node_id), &node);
        env.storage().persistent().extend_ttl(
            &DataKey::Node(task.node_id),
            NODE_TTL_LEDGERS,
            NODE_TTL_LEDGERS,
        );

        env.events().publish(
            (symbol_short!("slashed"), task.node_id),
            slash_amount,
        );
    }

    // ── Views ─────────────────────────────────────────────────────────────

    pub fn get_node(env: Env, node_id: u32) -> NodeInfo {
        env.storage()
            .persistent()
            .get(&DataKey::Node(node_id))
            .expect("node not found")
    }

    pub fn get_task(env: Env, task_id: u64) -> Task {
        env.storage()
            .temporary()
            .get(&DataKey::Task(task_id))
            .expect("task not found")
    }

    pub fn node_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::NodeCount).unwrap_or(0)
    }

    pub fn task_count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::TaskCount).unwrap_or(0)
    }

    pub fn get_treasury(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Treasury)
            .unwrap_or_else(|| env.storage().instance().get(&DataKey::Admin).unwrap())
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::Address as _,
        token::{Client as TokenClient, StellarAssetClient},
        Env,
    };

    fn setup() -> (Env, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();

        let admin    = Address::generate(&env);
        let verifier = Address::generate(&env);
        let operator = Address::generate(&env);
        let client   = Address::generate(&env);

        (env, admin, verifier, operator, client)
    }

    fn create_token(env: &Env, admin: &Address) -> Address {
        let token_id = env.register_stellar_asset_contract_v2(admin.clone());
        token_id.address()
    }

    #[test]
    fn test_register_and_submit() {
        let (env, admin, verifier, operator, client) = setup();
        let token_addr = create_token(&env, &admin);

        // Mint tokens
        let stellar_asset = StellarAssetClient::new(&env, &token_addr);
        stellar_asset.mint(&operator, &10_000_0000000i128);
        stellar_asset.mint(&client,   &1_000_0000000i128);

        let pool_id = env.register(AuraNodePool, ());
        let pool    = AuraNodePoolClient::new(&env, &pool_id);

        pool.initialize(&admin, &verifier, &1_000_0000000i128);

        let node_id = pool.register_node(
            &operator,
            &BytesN::from_array(&env, &[1u8; 32]),
            &1_000_0000000i128,
            &token_addr,
        );
        assert_eq!(node_id, 0);

        let task_id = pool.submit_task(
            &client,
            &node_id,
            &BytesN::from_array(&env, &[2u8; 32]),
            &100_0000000i128,
            &token_addr,
        );
        assert_eq!(task_id, 0);

        let task = pool.get_task(&task_id);
        assert_eq!(task.status, TaskStatus::Assigned);
    }

    #[test]
    fn test_slash_transfers_to_treasury() {
        let (env, admin, verifier, operator, client) = setup();
        let token_addr = create_token(&env, &admin);
        let treasury = Address::generate(&env);

        let stellar_asset = StellarAssetClient::new(&env, &token_addr);
        stellar_asset.mint(&operator, &10_000_0000000i128);
        stellar_asset.mint(&client,   &1_000_0000000i128);

        let pool_id = env.register(AuraNodePool, ());
        let pool    = AuraNodePoolClient::new(&env, &pool_id);

        pool.initialize(&admin, &verifier, &1_000_0000000i128);
        pool.set_treasury(&admin, &treasury);

        let node_id = pool.register_node(
            &operator,
            &BytesN::from_array(&env, &[1u8; 32]),
            &5_000_0000000i128,
            &token_addr,
        );

        let task_id = pool.submit_task(
            &client,
            &node_id,
            &BytesN::from_array(&env, &[2u8; 32]),
            &100_0000000i128,
            &token_addr,
        );

        pool.slash_node(&task_id);

        let node = pool.get_node(&node_id);
        // 20% of 5_000 = 1_000 slashed → remaining 4_000
        assert_eq!(node.stake, 4_000_0000000i128);
        assert_eq!(node.tasks_failed, 1);

        // Verify treasury received the 1_000 slashed collateral
        let treasury_bal = TokenClient::new(&env, &token_addr).balance(&treasury);
        assert_eq!(treasury_bal, 1_000_0000000i128);

        // Verify client was refunded their 100 bounty
        let client_bal = TokenClient::new(&env, &token_addr).balance(&client);
        assert_eq!(client_bal, 1_000_0000000i128);
    }

    #[test]
    fn test_unstake_and_deregister() {
        let (env, admin, verifier, operator, _client) = setup();
        let token_addr = create_token(&env, &admin);

        let stellar_asset = StellarAssetClient::new(&env, &token_addr);
        stellar_asset.mint(&operator, &10_000_0000000i128);

        let pool_id = env.register(AuraNodePool, ());
        let pool    = AuraNodePoolClient::new(&env, &pool_id);

        pool.initialize(&admin, &verifier, &1_000_0000000i128);

        let node_id = pool.register_node(
            &operator,
            &BytesN::from_array(&env, &[1u8; 32]),
            &5_000_0000000i128,
            &token_addr,
        );

        // Unstake 2,000
        pool.unstake(&node_id, &2_000_0000000i128);
        let node = pool.get_node(&node_id);
        assert_eq!(node.stake, 3_000_0000000i128);
        assert!(node.active);

        // Deregister node entirely
        pool.deregister_node(&node_id);
        let node = pool.get_node(&node_id);
        assert_eq!(node.stake, 0);
        assert!(!node.active);

        // Operator has full 10,000 back
        let operator_bal = TokenClient::new(&env, &token_addr).balance(&operator);
        assert_eq!(operator_bal, 10_000_0000000i128);
    }

    #[test]
    fn test_client_cancel_task() {
        let (env, admin, verifier, operator, client) = setup();
        let token_addr = create_token(&env, &admin);

        let stellar_asset = StellarAssetClient::new(&env, &token_addr);
        stellar_asset.mint(&operator, &5_000_0000000i128);
        stellar_asset.mint(&client,   &1_000_0000000i128);

        let pool_id = env.register(AuraNodePool, ());
        let pool    = AuraNodePoolClient::new(&env, &pool_id);

        pool.initialize(&admin, &verifier, &1_000_0000000i128);

        let node_id = pool.register_node(
            &operator,
            &BytesN::from_array(&env, &[1u8; 32]),
            &1_000_0000000i128,
            &token_addr,
        );

        let task_id = pool.submit_task(
            &client,
            &node_id,
            &BytesN::from_array(&env, &[2u8; 32]),
            &250_0000000i128,
            &token_addr,
        );

        // Client cancels task
        pool.cancel_task(&task_id);

        let task = pool.get_task(&task_id);
        assert_eq!(task.status, TaskStatus::Failed);

        // Client got full bounty back
        let client_bal = TokenClient::new(&env, &token_addr).balance(&client);
        assert_eq!(client_bal, 1_000_0000000i128);
    }
}
