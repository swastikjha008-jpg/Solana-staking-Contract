use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod staking {
    use super::*;

    /// CPI -> System Program `create_account` (done by Anchor's `init`).
    pub fn init(ctx: Context<InitStake>) -> Result<()> {
        let s = &mut ctx.accounts.stake;
        s.owner = ctx.accounts.user.key();
        s.last_update = Clock::get()?.unix_timestamp;
        s.bump = ctx.bumps.stake;
        s.vault_bump = ctx.bumps.vault;
        Ok(())
    }

    /// CPI -> System Program `transfer` (user signs).
    pub fn stake(ctx: Context<Manage>, amount: u64) -> Result<()> {
        ctx.accounts.stake.accrue()?;
        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.user.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        let s = &mut ctx.accounts.stake;
        s.amount = s.amount.checked_add(amount).ok_or(StakeError::Math)?;
        Ok(())
    }

    /// CPI -> System Program `transfer` (vault PDA signs).
    pub fn unstake(ctx: Context<Manage>, amount: u64) -> Result<()> {
        let s = &mut ctx.accounts.stake;
        s.accrue()?;
        s.amount = s.amount.checked_sub(amount).ok_or(StakeError::Insufficient)?;

        let user = ctx.accounts.user.key();
        let seeds: &[&[u8]] = &[b"vault", user.as_ref(), &[s.vault_bump]];
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.user.to_account_info(),
                },
                &[seeds],
            ),
            amount,
        )
    }

    pub fn claim_points(ctx: Context<Manage>) -> Result<()> {
        ctx.accounts.stake.accrue()
    }
}

#[derive(Accounts)]
pub struct InitStake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init, payer = user, space = 8 + StakeAccount::INIT_SPACE,
        seeds = [b"stake", user.key().as_ref()], bump
    )]
    pub stake: Account<'info, StakeAccount>,
    #[account(seeds = [b"vault", user.key().as_ref()], bump)]
    pub vault: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Manage<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, seeds = [b"stake", user.key().as_ref()], bump = stake.bump)]
    pub stake: Account<'info, StakeAccount>,
    #[account(mut, seeds = [b"vault", user.key().as_ref()], bump = stake.vault_bump)]
    pub vault: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct StakeAccount {
    pub owner: Pubkey,
    pub amount: u64,
    /// lamport-seconds staked (divide by 1e9 for 1 point per SOL per second)
    pub points: u128,
    pub last_update: i64,
    pub bump: u8,
    pub vault_bump: u8,
}

impl StakeAccount {
    fn accrue(&mut self) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let dt = now.saturating_sub(self.last_update).max(0) as u128;
        self.points = self.points.checked_add(self.amount as u128 * dt).ok_or(StakeError::Math)?;
        self.last_update = now;
        Ok(())
    }
}

#[error_code]
pub enum StakeError {
    #[msg("Math overflow")]
    Math,
    #[msg("Insufficient staked amount")]
    Insufficient,
}
