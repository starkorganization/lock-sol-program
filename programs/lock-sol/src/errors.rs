use anchor_lang::prelude::*;

#[error_code]
pub enum LockErrors { 

    #[msg("Amount must be greater than 0")]
    AmountMustBeGreaterThan0,

    #[msg("PDA not enough funds")]
    PDANotEnoughFunds,

    #[msg("Lock not expired")]
    LockNotExpired,
}