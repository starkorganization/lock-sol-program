use anchor_lang::prelude::*;

use crate::state::LockAccount;
use crate::errors::LockErrors;

pub fn deposit_sol(ctx: Context<Deposit>, amount: u64) -> Result<()> {

    let lock_account = &mut ctx.accounts.lock_account;

    require!(
        amount > 0, 
        LockErrors::AmountMustBeGreaterThan0
    );

    let ix = anchor_lang
    ::solana_program
    ::system_instruction
    ::transfer(
        &mut ctx.accounts.signer.key(), 
        &lock_account.key(), 
        amount
    );

    anchor_lang
    ::solana_program
    ::program
    ::invoke(
        &ix, 
        &mut [
            ctx.accounts.signer.to_account_info(), //é quem vai enviar o dinheiro
            lock_account.to_account_info(), //é quem vai receber o dinheiro
            ctx.accounts.system_program.to_account_info(), //o que isso significa? é como se fosse o contrato que vai ser chamado
        ]
    )?;

    lock_account.amount += amount;
    lock_account.lock_timestamp = Clock::get()?.unix_timestamp;

    Ok(())

}

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct Deposit<'info> {

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init_if_needed,
        payer = signer,
        space = 8 + LockAccount::INIT_SPACE,
        seeds = [b"lock_account", signer.key().as_ref()],
        bump,
    )]

    pub lock_account: Account<'info, LockAccount>,

    pub system_program: Program<'info, System>,
    
}