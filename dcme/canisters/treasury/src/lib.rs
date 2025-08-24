use candid::{CandidType, Principal};
use ic_cdk::{query, update};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Account { pub owner: Principal, pub subaccount: Option<Vec<u8>> }
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Share { pub payee: Account, pub bps: u16 }

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct TransferArg {
    pub to: Account,
    pub amount: u128,
    pub fee: Option<u128>,
    pub memo: Option<Vec<u8>>,
    pub created_at_time: Option<u64>,
    pub from_subaccount: Option<Vec<u8>>,
}

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct SplitItem { pub to: Account, pub amount: u128, pub block: u128 }
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct SplitResult { pub payouts: Vec<SplitItem> }

#[ic_cdk::derive::export_service]
pub trait Icrc1Ledger {
    fn icrc1_transfer(arg: TransferArg) -> Result<u128, String>;
}

thread_local! { static LEDGER: std::cell::RefCell<Option<Principal>> = std::cell::RefCell::new(None); }

#[update]
pub fn init_ledger(ledger: Principal) { LEDGER.with(|l| *l.borrow_mut() = Some(ledger)); }

#[update]
pub async fn split_and_pay(total_e8s: u128, shares: Vec<Share>) -> Result<SplitResult, String> {
    if shares.is_empty() { return Err("no shares".into()); }
    let sum_bps: u32 = shares.iter().map(|s| s.bps as u32).sum();
    if sum_bps > 10_000 { return Err("bps > 100%".into()); }

    let mut payouts: Vec<(Account, u128)> = Vec::new();
    let mut acc_sum: u128 = 0;
    for s in &shares {
        let p = total_e8s.saturating_mul(s.bps as u128) / 10_000u128;
        payouts.push((s.payee.clone(), p));
        acc_sum = acc_sum.saturating_add(p);
    }
    let remainder = total_e8s.saturating_sub(acc_sum);
    if remainder > 0 {
        if let Some(last) = payouts.last_mut() { last.1 = last.1.saturating_add(remainder); }
    }

    let ledger = LEDGER.with(|l| l.borrow().ok_or("ledger not set"))?;
    let mut results: Vec<SplitItem> = Vec::new();
    for (to, amount) in payouts.into_iter() {
        let arg = TransferArg { to: to.clone(), amount, fee: None, memo: None, created_at_time: None, from_subaccount: None };
        let (res,): (Result<u128, String>,) =
            ic_cdk::api::call::call(ledger, "icrc1_transfer", (arg,)).await
            .map_err(|e| format!("ledger call failed: {:?}", e))?;
        let block = res.map_err(|e| format!("transfer err: {}", e))?;
        results.push(SplitItem { to, amount, block });
    }
    Ok(SplitResult { payouts: results })
}

#[query]
fn __get_candid_interface_tmp_hack() -> String {
    use ic_cdk::export::candid::export_service;
    export_service!();
    __export_service()
}
