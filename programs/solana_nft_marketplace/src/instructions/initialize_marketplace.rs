use anchor_lang::prelude::*;

use crate::{
    constants::*,
    error::*,
    states::marketplace::*
};

#[derive(Accounts)]
pub struct InitializeMarketplace <'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Marketplace::INIT_SPACE,
        seeds = [MARKETPLACE_SEED],
        bump
    )]
    pub marketplace: Account<'info, Marketplace>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeMarketplace>,
    fee_recipient:Pubkey,
    fee_basis_points:u16,
) -> Result<()> {

    require!(fee_basis_points <= MAX_FEE_BPS, MarketplaceError::InvalidFee);

    let marketplace = &mut ctx.accounts.marketplace;
    marketplace.authority = ctx.accounts.authority.key();
    marketplace.fee_recipient = fee_recipient;
    marketplace.fee_basis_points = fee_basis_points;
    marketplace.bump = ctx.bumps.marketplace;
    marketplace.is_paused = false;

    Ok(())
}

