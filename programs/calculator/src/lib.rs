use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("6XdbqGsnhtrrVgmqDEmu3mBt9kbht9UTmJCtT2SpdUiy");

#[program]
pub mod calculator {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn add(ctx: Context<Add>, num1: u8, num2: u8) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);

        add::handler(ctx, num1, num2)?;
        Ok(())
    }

    pub fn sub(ctx: Context<Sub>, num1: u8, num2: u8) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);

        sub::handler(ctx, num1, num2)?;
        Ok(())
    }
}
