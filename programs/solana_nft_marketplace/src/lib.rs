pub mod constants;
pub mod error;
pub mod instructions;
pub mod states;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use states::*;

declare_id!("4NAio9aA6WBFT7B6XeYZ5yZ7fB35WXmEny3G7P2DGm8f");

#[program]
pub mod solana_nft_marketplace {
    use super::*;

    pub fn initialize_marketplace(
        ctx: Context<InitializeMarketplace>,
        fee_recipient:Pubkey,
        fee_basis_points:u16
    ) -> Result<()> {
        instructions::initialize_marketplace::handler(ctx, fee_recipient, fee_basis_points)
    }

}
