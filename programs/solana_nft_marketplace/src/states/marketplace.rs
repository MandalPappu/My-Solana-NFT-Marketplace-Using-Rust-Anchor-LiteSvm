use anchor_lang::prelude::*;


#[account]
#[derive(InitSpace)]
pub struct Marketplace {

    pub authority: Pubkey,

    pub fee_recipient: Pubkey,

    pub fee_basis_points: u16,

    pub bump: u8,
    
    pub is_paused: bool
}


