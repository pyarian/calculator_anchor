use anchor_lang::prelude::*;

#[account]
pub struct CalResult {
    pub result: u8,
    pub payer: Pubkey,
}
