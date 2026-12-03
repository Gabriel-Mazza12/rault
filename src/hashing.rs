use std::{hash::Hasher, result};
use  sha2::{Sha256,Digest};
use hex;

pub fn hash_pass(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password);
    let finalHash = hasher.finalize();

    //encode bytes into string
    let hash_string = hex::encode(finalHash);


  hash_string
}