#![forbid(unsafe_code)]
pub use avm_subscription_core::*;
#[cfg(all(target_arch = "wasm32", feature = "guest"))]
avm_contract_sdk::export_message_contract!(NetworkHub, arena_bytes = 131072);

/// Immutable wallet bindings for a fresh deployment; core rules are unchanged.
pub type NetworkHub = avm_wallet_gateway::Gateway<Hub,true,NetworkWalletPolicy>;

/// Verified key delegation adds only identities recognized by application state.
pub struct NetworkWalletPolicy;
impl avm_wallet_gateway::WalletPolicy for NetworkWalletPolicy {
    const ENABLED:bool=true;
    fn has_role(state:&[u8],key:&[u8;32])->bool {
        State::decode(state).is_ok_and(|s| s.config.admin==*key || s.proposed_admin==*key || s.wallets.iter().chain(s.merchants.iter()).any(|w|w.owner==*key))
    }
    fn transient(method:u64)->bool { method==ids::TOPUP }
}
