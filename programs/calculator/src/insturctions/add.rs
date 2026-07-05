#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)]
    pub calc_acc: Account<'info, CalResult>,
}

pub fn handler(ctx: Context<Add>, num1: i64, num2: i64) -> Result<()> {
    ctx.accounts.calc_acc.result = num1 + num2;
    msg!("Result of addition: {}", ctx.accounts.calc_acc.result);
    Ok(())
}
