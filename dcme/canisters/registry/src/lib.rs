use candid::{CandidType, Principal};
use ic_cdk::{query, update};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type ContentId = u64;

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Account { pub owner: Principal, pub subaccount: Option<Vec<u8>> }
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Share { pub payee: Account, pub bps: u16 }

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub enum LicenseType { Personal, Commercial, Editorial }

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub enum StoragePtr {
    Ipfs { cid: String, sha256: Vec<u8> },
    Chunks { total: u32, sha256: Vec<u8> },
}

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Price { pub kind: LicenseType, pub amount_e8s: u128 }

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Content {
    pub id: ContentId,
    pub owner: Principal,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub created_at: u64,
    pub storage: StoragePtr,
    pub royalty: Vec<Share>,
    pub license_prices: Vec<Price>,
    pub nft_id: Option<u128>,
}

thread_local! {
    static CONTENTS: std::cell::RefCell<BTreeMap<ContentId, Content>> = std::cell::RefCell::new(BTreeMap::new());
    static NEXT_ID: std::cell::RefCell<ContentId> = std::cell::RefCell::new(1);
}

#[update]
pub fn register_content(
    title: String,
    description: String,
    tags: Vec<String>,
    storage: StoragePtr,
    royalty: Vec<Share>,
    license_prices: Vec<Price>,
) -> ContentId {
    let caller = ic_cdk::api::caller();
    assert!(royalty.iter().map(|s| s.bps as u32).sum::<u32>() <= 10_000);
    let id = NEXT_ID.with(|n| { let mut v = n.borrow_mut(); let id = *v; *v += 1; id });
    let content = Content {
        id,
        owner: caller,
        title,
        description,
        tags,
        created_at: ic_cdk::api::time(),
        storage,
        royalty,
        license_prices,
        nft_id: None,
    };
    CONTENTS.with(|m| m.borrow_mut().insert(id, content));
    id
}

#[query]
pub fn get_content(id: ContentId) -> Option<Content> {
    CONTENTS.with(|m| m.borrow().get(&id).cloned())
}

#[query]
pub fn search(term: String, tag: Option<String>, owner: Option<Principal>) -> Vec<Content> {
    CONTENTS.with(|m| {
        m.borrow()
            .values()
            .filter(|c| {
                let t = term.to_lowercase();
                (t.is_empty() || c.title.to_lowercase().contains(&t))
                    && tag.as_ref().map(|tg| c.tags.iter().any(|x| x == tg)).unwrap_or(true)
                    && owner.map(|o| c.owner == o).unwrap_or(true)
            })
            .cloned()
            .collect()
    })
}

#[query]
fn __get_candid_interface_tmp_hack() -> String {
    use ic_cdk::export::candid::export_service;
    export_service!();
    __export_service()
}
