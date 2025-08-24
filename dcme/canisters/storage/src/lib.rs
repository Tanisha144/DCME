use candid::CandidType;
use ic_cdk::{query, update};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Chunk { pub ix: u32, pub data: Vec<u8> }

thread_local! {
  static BLOBS: std::cell::RefCell<BTreeMap<u64, Vec<Vec<u8>>>> =
    std::cell::RefCell::new(BTreeMap::new());
}

#[update]
pub fn begin_blob(total_chunks: u32) -> u64 {
  let id = ic_cdk::api::time();
  BLOBS.with(|m| { m.borrow_mut().insert(id, vec![Vec::new(); total_chunks as usize]); });
  id
}

#[update]
pub fn put_chunk(blob_id: u64, chunk: Chunk) {
  BLOBS.with(|m| if let Some(v) = m.borrow_mut().get_mut(&blob_id) { v[chunk.ix as usize] = chunk.data });
}

#[query]
pub fn get_chunk(blob_id: u64, ix: u32) -> Option<Vec<u8>> {
  BLOBS.with(|m| m.borrow().get(&blob_id).and_then(|v| v.get(ix as usize).cloned()))
}

#[query]
fn __get_candid_interface_tmp_hack() -> String {
    use ic_cdk::export::candid::export_service;
    export_service!();
    __export_service()
}
