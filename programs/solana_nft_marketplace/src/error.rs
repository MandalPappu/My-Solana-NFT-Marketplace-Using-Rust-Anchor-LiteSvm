use anchor_lang::prelude::*;

#[error_code]
pub enum MarketplaceError {
    #[msg("Invalid marketplace fee")]
    InvalidFee,

    #[msg("Unauthorized access")]
    Unauthorized,

    #[msg("Marketplace is paused")]
    MarketplacePaused,

    #[msg("Invalid listing price")]
    InvalidPrice,

    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
}