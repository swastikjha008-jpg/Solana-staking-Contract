use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    clock::Clock,
    entrypoint,
    entrypoint::ProgramResult,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction,
    sysvar::Sysvar,
};

entrypoint!(process);

#[derive(BorshSerialize, BorshDeserialize)]
pub enum Ix {
    Init,
    Stake(u64),
    Unstake(u64),
    ClaimPoints,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct StakeAccount {
    pub owner: Pubkey,
    pub amount: u64,
    /// lamport-seconds staked (divide by 1e9 for 1 point per SOL per second)
    pub points: u128,
    pub last_update: i64,
}

impl StakeAccount {
    pub const LEN: usize = 32 + 8 + 16 + 8;

    fn accrue(&mut self) -> Result<(), ProgramError> {
        let now = Clock::get()?.unix_timestamp;
        let dt = now.saturating_sub(self.last_update).max(0) as u128;
        self.points = self.points.checked_add(self.amount as u128 * dt).ok_or(ProgramError::ArithmeticOverflow)?;
        self.last_update = now;
        Ok(())
    }
}

/// Accounts: [user (signer, w), stake PDA (w), vault PDA (w), system program]
pub fn process(pid: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let it = &mut accounts.iter();
    let (user, stake, vault, sys) = (
        next_account_info(it)?,
        next_account_info(it)?,
        next_account_info(it)?,
        next_account_info(it)?,
    );
    if !user.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    let (stake_key, stake_bump) = Pubkey::find_program_address(&[b"stake", user.key.as_ref()], pid);
    let (vault_key, vault_bump) = Pubkey::find_program_address(&[b"vault", user.key.as_ref()], pid);
    if *stake.key != stake_key || *vault.key != vault_key {
        return Err(ProgramError::InvalidSeeds);
    }

    let ix = Ix::try_from_slice(data)?;
    if let Ix::Init = ix {
        let seeds: &[&[u8]] = &[b"stake", user.key.as_ref(), &[stake_bump]];
        let rent = Rent::get()?.minimum_balance(StakeAccount::LEN);
        if stake.lamports() == 0 {
            // CPI -> System Program create_account (stake PDA signs)
            invoke_signed(
                &system_instruction::create_account(user.key, stake.key, rent, StakeAccount::LEN as u64, pid),
                &[user.clone(), stake.clone(), sys.clone()],
                &[seeds],
            )?;
        } else {
            // PDA was pre-funded by someone (create_account would fail): top up, allocate, assign
            let need = rent.saturating_sub(stake.lamports());
            if need > 0 {
                invoke(
                    &system_instruction::transfer(user.key, stake.key, need),
                    &[user.clone(), stake.clone(), sys.clone()],
                )?;
            }
            invoke_signed(
                &system_instruction::allocate(stake.key, StakeAccount::LEN as u64),
                &[stake.clone(), sys.clone()],
                &[seeds],
            )?;
            invoke_signed(&system_instruction::assign(stake.key, pid), &[stake.clone(), sys.clone()], &[seeds])?;
        }
        let s = StakeAccount { owner: *user.key, amount: 0, points: 0, last_update: Clock::get()?.unix_timestamp };
        return s.serialize(&mut &mut stake.data.borrow_mut()[..]).map_err(Into::into);
    }

    if stake.owner != pid {
        return Err(ProgramError::IllegalOwner);
    }
    let mut s = StakeAccount::try_from_slice(&stake.data.borrow())?;
    s.accrue()?;

    match ix {
        Ix::Stake(amount) => {
            // CPI -> System Program transfer (user signs)
            invoke(
                &system_instruction::transfer(user.key, vault.key, amount),
                &[user.clone(), vault.clone(), sys.clone()],
            )?;
            s.amount = s.amount.checked_add(amount).ok_or(ProgramError::ArithmeticOverflow)?;
        }
        Ix::Unstake(amount) => {
            s.amount = s.amount.checked_sub(amount).ok_or(ProgramError::InsufficientFunds)?;
            // CPI -> System Program transfer (vault PDA signs)
            invoke_signed(
                &system_instruction::transfer(vault.key, user.key, amount),
                &[vault.clone(), user.clone(), sys.clone()],
                &[&[b"vault", user.key.as_ref(), &[vault_bump]]],
            )?;
        }
        _ => {}
    }
    s.serialize(&mut &mut stake.data.borrow_mut()[..]).map_err(Into::into)
}
