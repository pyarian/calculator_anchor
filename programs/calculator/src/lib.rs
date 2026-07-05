use anchor_lang::prelude::*;

use crate::{add, initialize};
declare_id!("6XdbqGsnhtrrVgmqDEmu3mBt9kbht9UTmJCtT2SpdUiy");

#[program]
pub mod calculator {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn add(ctx: Context<Add>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);

        add::handler(ctx, 5, 10)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
