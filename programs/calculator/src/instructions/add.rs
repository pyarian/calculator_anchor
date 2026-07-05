use crate::state::CalResult;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)]
    pub calc_acc: Account<'info, CalResult>,
}

pub fn handler(ctx: Context<Add>, num1: u8, num2: u8) -> Result<()> {
    ctx.accounts.calc_acc.result = num1 + num2;
    msg!("Result of addition: {}", ctx.accounts.calc_acc.result);
    Ok(())
}
