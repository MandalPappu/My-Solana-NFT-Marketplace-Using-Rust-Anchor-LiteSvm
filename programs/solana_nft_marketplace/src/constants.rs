use anchor_lang::prelude::*;

#[constant]
pub const MARKETPLACE_SEED: &[u8] = b"marketplace";

#[constant]
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] =
    b"marketplace_authority";

#[constant]
pub const LISTING_SEED: &[u8] = b"listing";

#[constant]
pub const USER_PROFILE_SEED: &[u8] = b"user_profile";

#[constant]
pub const MAX_FEE_BPS: u16 = 1000; // 10%
