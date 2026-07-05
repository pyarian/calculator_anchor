use crate::CalResult;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer=user,
        space = 8 + CalResult::INIT_SPACE,
    )]
    pub calc_account: Account<'info, CalResult>,
    pub system_program: Program<'info, System>,
}
