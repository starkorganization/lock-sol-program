pub mod state;
pub mod errors;
pub mod instructions;

use anchor_lang::prelude::*;

use instructions::*;

declare_id!("NSaDbgPthVhX4dpRouXCtcYV1LjBAbim5Ca1CdGpG1A");

#[program]
pub mod lock_sol {
    use super::*;

    pub fn deposit_sol(ctx: Context<Deposit>, amount: u64) -> Result<()> {

        instructions::deposit_sol(ctx, amount)?;

        Ok(())

    }

    pub fn withdraw_sol(ctx: Context<Withdraw>, amount: u64 ) -> Result<()> {

        instructions::withdraw_sol(ctx, amount)?;

        Ok(())
        
    }
    
}
