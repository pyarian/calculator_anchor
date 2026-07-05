use crate::state::CalResult;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer=user,
        space = 8 + 1+32,
    )]
    pub calc_account: Account<'info, CalResult>,
    pub system_program: Program<'info, System>,
}
