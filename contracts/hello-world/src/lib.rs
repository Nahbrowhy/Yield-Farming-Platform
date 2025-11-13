#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Structure to track user stake information
#[contracttype]
#[derive(Clone)]
pub struct StakeInfo {
    pub user: Address,
    pub amount: u64,
    pub stake_time: u64,
    pub pool_id: u64,
}

// Structure to track pool information
#[contracttype]
#[derive(Clone)]
pub struct Pool {
    pub pool_id: u64,
    pub total_staked: u64,
    pub reward_rate: u64, // Reward per second per token staked
    pub active: bool,
}

// Storage keys
const POOL_COUNT: Symbol = symbol_short!("P_COUNT");

#[contracttype]
pub enum PoolBook {
    Pool(u64)
}

#[contracttype]
pub enum StakeBook {
    Stake(Address, u64) // User address and pool_id
}

#[contract]
pub struct YieldFarmingContract;

#[contractimpl]
impl YieldFarmingContract {
    
    // Function 1: Create a new farming pool
    pub fn create_pool(env: Env, reward_rate: u64) -> u64 {
        let mut pool_count: u64 = env.storage().instance().get(&POOL_COUNT).unwrap_or(0);
        pool_count += 1;
        
        let new_pool = Pool {
            pool_id: pool_count,
            total_staked: 0,
            reward_rate,
            active: true,
        };
        
        env.storage().instance().set(&PoolBook::Pool(pool_count), &new_pool);
        env.storage().instance().set(&POOL_COUNT, &pool_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Pool Created with ID: {}", pool_count);
        pool_count
    }
    
    // Function 2: Stake tokens in a pool
    pub fn stake_tokens(env: Env, user: Address, pool_id: u64, amount: u64) {
        user.require_auth();
        
        let mut pool = Self::view_pool(env.clone(), pool_id);
        
        if !pool.active {
            log!(&env, "Pool is not active!");
            panic!("Pool is not active!");
        }
        
        if amount == 0 {
            log!(&env, "Amount must be greater than 0");
            panic!("Amount must be greater than 0");
        }
        
        let stake_time = env.ledger().timestamp();
        let stake_key = StakeBook::Stake(user.clone(), pool_id);
        
        let mut stake_info = env.storage().instance().get(&stake_key).unwrap_or(StakeInfo {
            user: user.clone(),
            amount: 0,
            stake_time,
            pool_id,
        });
        
        stake_info.amount += amount;
        stake_info.stake_time = stake_time;
        pool.total_staked += amount;
        
        env.storage().instance().set(&stake_key, &stake_info);
        env.storage().instance().set(&PoolBook::Pool(pool_id), &pool);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "User staked {} tokens in Pool {}", amount, pool_id);
    }
    
    // Function 3: Calculate and view rewards
    pub fn calculate_rewards(env: Env, user: Address, pool_id: u64) -> u64 {
        let stake_key = StakeBook::Stake(user.clone(), pool_id);
        let stake_info: StakeInfo = env.storage().instance().get(&stake_key).unwrap_or(StakeInfo {
            user: user.clone(),
            amount: 0,
            stake_time: 0,
            pool_id,
        });
        
        if stake_info.amount == 0 {
            return 0;
        }
        
        let pool = Self::view_pool(env.clone(), pool_id);
        let current_time = env.ledger().timestamp();
        let time_staked = current_time - stake_info.stake_time;
        
        let rewards = (stake_info.amount * pool.reward_rate * time_staked) / 1000000;
        
        log!(&env, "User rewards: {}", rewards);
        rewards
    }
    
    // Function 4: Unstake tokens and claim rewards
    pub fn unstake_tokens(env: Env, user: Address, pool_id: u64) -> u64 {
        user.require_auth();
        
        let stake_key = StakeBook::Stake(user.clone(), pool_id);
        let stake_info: StakeInfo = env.storage().instance().get(&stake_key).unwrap_or(StakeInfo {
            user: user.clone(),
            amount: 0,
            stake_time: 0,
            pool_id,
        });
        
        if stake_info.amount == 0 {
            log!(&env, "No tokens staked!");
            panic!("No tokens staked!");
        }
        
        let rewards = Self::calculate_rewards(env.clone(), user.clone(), pool_id);
        let mut pool = Self::view_pool(env.clone(), pool_id);
        
        pool.total_staked -= stake_info.amount;
        
        env.storage().instance().remove(&stake_key);
        env.storage().instance().set(&PoolBook::Pool(pool_id), &pool);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "User unstaked {} tokens and earned {} rewards", stake_info.amount, rewards);
        rewards
    }
    
    // View function: Get pool details
    pub fn view_pool(env: Env, pool_id: u64) -> Pool {
        env.storage().instance().get(&PoolBook::Pool(pool_id)).unwrap_or(Pool {
            pool_id: 0,
            total_staked: 0,
            reward_rate: 0,
            active: false,
        })
    }
    
    // View function: Get user stake info
    pub fn view_stake(env: Env, user: Address, pool_id: u64) -> StakeInfo {
        let stake_key = StakeBook::Stake(user.clone(), pool_id);
        env.storage().instance().get(&stake_key).unwrap_or(StakeInfo {
            user,
            amount: 0,
            stake_time: 0,
            pool_id,
        })
    }
}