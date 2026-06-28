#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, Symbol};

/// Stablecoin Reserve contract.
///
/// Tracks the off-chain and on-chain reserves that back a stablecoin issued on
/// Stellar. Custodians register and deposit reserves (across multiple assets),
/// auditors publish signed attestations describing the latest total backing and
/// total supply, and any observer can read the current reserve ratio.
///
/// This contract is intentionally distinct from an insurance coverage pool: it is
/// a proof-of-reserves transparency layer for the stablecoin peg itself, not a
/// claims engine.
#[contract]
pub struct StablecoinReserve;

// Short symbols (<= 9 chars) used as storage keys.
const KEY_INIT: Symbol = Symbol::short("init");
const KEY_CUST: Symbol = Symbol::short("cust");
const KEY_BAL: Symbol = Symbol::short("bal");
const KEY_ACNT: Symbol = Symbol::short("acnt");
const KEY_BAK: Symbol = Symbol::short("bak");
const KEY_SUP: Symbol = Symbol::short("sup");
const KEY_AUD: Symbol = Symbol::short("aud");
const KEY_RHA: Symbol = Symbol::short("rha");
const KEY_LTS: Symbol = Symbol::short("lts");

#[contractimpl]
impl StablecoinReserve {
    /// Initialize the reserve registry. Must be called once. The caller becomes
    /// the first custodian and is allowed to add more custodians later.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&KEY_INIT) {
            panic!("already initialized");
        }
        admin.require_auth();

        let mut custodians: Map<Address, bool> = Map::new(&env);
        custodians.set(admin.clone(), true);

        env.storage().instance().set(&KEY_INIT, &true);
        env.storage().instance().set(&KEY_CUST, &custodians);
        env.storage()
            .instance()
            .set(&KEY_BAL, &Map::<Address, i128>::new(&env));
        env.storage().instance().set(&KEY_ACNT, &0u32);
    }

    /// Add a new custodian. Only callable by an existing custodian.
    pub fn add_custodian(env: Env, caller: Address, new_custodian: Address) {
        caller.require_auth();
        let mut custodians: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&KEY_CUST)
            .unwrap_or_else(|| Map::new(&env));
        if !custodians.get(caller.clone()).unwrap_or(false) {
            panic!("caller is not a custodian");
        }
        custodians.set(new_custodian, true);
        env.storage().instance().set(&KEY_CUST, &custodians);
    }

    /// Record a deposit of `amount` units of `asset` into the global reserve pool.
    /// The `custodian` must authorize the call and be a registered custodian.
    /// No actual token transfer is performed in this contract: it is a tracking
    /// ledger that mirrors off-chain reserve movements.
    pub fn deposit_reserve(
        env: Env,
        custodian: Address,
        asset: Address,
        amount: i128,
    ) -> i128 {
        custodian.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        Self::assert_custodian(&env, &custodian);

        let mut balances: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&KEY_BAL)
            .unwrap_or_else(|| Map::new(&env));
        let current = balances.get(asset.clone()).unwrap_or(0);
        let updated = current + amount;
        balances.set(asset, updated);
        env.storage().instance().set(&KEY_BAL, &balances);
        updated
    }

    /// Record a withdrawal of `amount` units of `asset` from the global reserve
    /// pool. The `custodian` must authorize the call and be a registered
    /// custodian. Panics if the tracked balance for `asset` is insufficient.
    pub fn withdraw_reserve(
        env: Env,
        custodian: Address,
        asset: Address,
        amount: i128,
    ) -> i128 {
        custodian.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        Self::assert_custodian(&env, &custodian);

        let mut balances: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&KEY_BAL)
            .unwrap_or_else(|| Map::new(&env));
        let current = balances.get(asset.clone()).unwrap_or(0);
        if current < amount {
            panic!("insufficient reserve");
        }
        let updated = current - amount;
        balances.set(asset, updated);
        env.storage().instance().set(&KEY_BAL, &balances);
        updated
    }

    /// Publish a reserve attestation. The `auditor` authorizes and signs a
    /// snapshot of `total_backing` and `total_supply` of the stablecoin,
    /// together with a `report_hash` symbol that links to the detailed
    /// off-chain proof-of-reserves document (IPFS, HTTPS, etc.). Returns the
    /// new attestation count.
    pub fn attest(
        env: Env,
        auditor: Address,
        total_backing: i128,
        total_supply: i128,
        report_hash: Symbol,
    ) -> u32 {
        auditor.require_auth();
        if total_backing < 0 || total_supply < 0 {
            panic!("negative attestation values not allowed");
        }
        let count: u32 = env
            .storage()
            .instance()
            .get(&KEY_ACNT)
            .unwrap_or(0u32);

        env.storage().instance().set(&KEY_BAK, &total_backing);
        env.storage().instance().set(&KEY_SUP, &total_supply);
        env.storage().instance().set(&KEY_AUD, &auditor);
        env.storage().instance().set(&KEY_RHA, &report_hash);
        env.storage()
            .instance()
            .set(&KEY_LTS, &env.ledger().timestamp());
        env.storage().instance().set(&KEY_ACNT, &(count + 1));

        count + 1
    }

    /// Current reserve ratio in basis points (bps), computed from the latest
    /// attestation: `(total_backing * 10_000) / total_supply`. Returns `0` when
    /// no supply has been attested yet. A fully-backed stablecoin reads
    /// `10000` bps (100%).
    pub fn reserve_ratio(env: Env) -> u32 {
        let supply: i128 = env
            .storage()
            .instance()
            .get(&KEY_SUP)
            .unwrap_or(0i128);
        if supply <= 0 {
            return 0;
        }
        let backing: i128 = env
            .storage()
            .instance()
            .get(&KEY_BAK)
            .unwrap_or(0i128);
        if backing <= 0 {
            return 0;
        }
        let ratio = (backing * 10_000) / supply;
        if ratio < 0 {
            0
        } else {
            ratio as u32
        }
    }

    /// Total number of attestations published so far.
    pub fn attestation_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&KEY_ACNT)
            .unwrap_or(0u32)
    }

    /// Returns `true` if `addr` is a registered custodian.
    pub fn is_custodian(env: Env, addr: Address) -> bool {
        let custodians: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&KEY_CUST)
            .unwrap_or_else(|| Map::new(&env));
        custodians.get(addr).unwrap_or(false)
    }

    /// Currently tracked reserve balance of a specific `asset` contract.
    pub fn reserve_balance(env: Env, asset: Address) -> i128 {
        let balances: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&KEY_BAL)
            .unwrap_or_else(|| Map::new(&env));
        balances.get(asset).unwrap_or(0)
    }

    /// `report_hash` symbol stored with the most recent attestation.
    pub fn latest_report_hash(env: Env) -> Symbol {
        env.storage()
            .instance()
            .get(&KEY_RHA)
            .unwrap_or_else(|| Symbol::short("none"))
    }

    /// Helper: panic if `who` is not a registered custodian.
    fn assert_custodian(env: &Env, who: &Address) {
        let custodians: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&KEY_CUST)
            .unwrap_or_else(|| Map::new(env));
        if !custodians.get(who.clone()).unwrap_or(false) {
            panic!("address is not a registered custodian");
        }
    }
}
