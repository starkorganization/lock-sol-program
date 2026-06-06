use anchor_lang::prelude::*;
use crate::state::LockAccount;
use crate::errors::LockErrors;

pub fn withdraw_sol(ctx: Context<Withdraw>, amount: u64 ) -> Result<()> {

    let lock_account = &mut ctx.accounts.lock_account; //fazendo referencia ao account
    let lock_info = lock_account.to_account_info();
    let signer_info = ctx.accounts.signer.to_account_info();

    //se o amount for maior que 0, usa o amount passado como parametro, caso contrario, usa o amount do lock_account ( que é todo o dinheiro que foi depositado )
    let amount = if amount > 0 {
        amount
    } else {
        let rent = Rent::get()?.minimum_balance(lock_info.data_len());
        lock_info.lamports().saturating_sub(rent)
    };

    **lock_info.try_borrow_mut_lamports()? -= amount; //tenta pegar o lock_account e subtrair o amount
    **signer_info.try_borrow_mut_lamports()? += amount; //tenta pegar o signer e adicionar o amount

    require!(
        amount > 0,
        LockErrors::PDANotEnoughFunds
    );

    lock_account.amount -= amount;
    lock_account.lock_timestamp = 0;

    Ok(())

}

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct Withdraw<'info> {

    #[account(mut)] 
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"lock_account", signer.key().as_ref()],
        bump
    )]

    pub lock_account: Account<'info, LockAccount>,

    pub system_program: Program<'info, System>,

}