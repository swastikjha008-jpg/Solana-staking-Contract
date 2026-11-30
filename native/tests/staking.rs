use borsh::BorshDeserialize;
use solana_program_test::*;
use solana_sdk::{
    hash::Hash,
    instruction::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
};
use staking_native::{process, Ix, StakeAccount};

fn ix(pid: Pubkey, user: Pubkey, data: Ix) -> Instruction {
    let stake = Pubkey::find_program_address(&[b"stake", user.as_ref()], &pid).0;
    let vault = Pubkey::find_program_address(&[b"vault", user.as_ref()], &pid).0;
    Instruction::new_with_borsh(
        pid,
        &data,
        vec![
            AccountMeta::new(user, true),
            AccountMeta::new(stake, false),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    )
}

async fn send(b: &mut BanksClient, payer: &Keypair, bh: Hash, i: Instruction) -> bool {
    let tx = Transaction::new_signed_with_payer(&[i], Some(&payer.pubkey()), &[payer], bh);
    b.process_transaction(tx).await.is_ok()
}

#[tokio::test]
async fn staking_flow() {
    let pid = Pubkey::new_unique();
    let (mut b, payer, bh) = ProgramTest::new("staking_native", pid, processor!(process)).start().await;
    let user = payer.pubkey();
    let stake = Pubkey::find_program_address(&[b"stake", user.as_ref()], &pid).0;
    let vault = Pubkey::find_program_address(&[b"vault", user.as_ref()], &pid).0;

    assert!(send(&mut b, &payer, bh, ix(pid, user, Ix::Init)).await);
    assert!(send(&mut b, &payer, bh, ix(pid, user, Ix::Stake(LAMPORTS_PER_SOL))).await);
    assert_eq!(b.get_balance(vault).await.unwrap(), LAMPORTS_PER_SOL);

    assert!(send(&mut b, &payer, bh, ix(pid, user, Ix::Unstake(LAMPORTS_PER_SOL / 2))).await);
    assert_eq!(b.get_balance(vault).await.unwrap(), LAMPORTS_PER_SOL / 2);

    assert!(send(&mut b, &payer, bh, ix(pid, user, Ix::ClaimPoints)).await);
    let acc = b.get_account(stake).await.unwrap().unwrap();
    let s = StakeAccount::try_from_slice(&acc.data).unwrap();
    assert_eq!(s.amount, LAMPORTS_PER_SOL / 2);

    // over-unstake must fail
    assert!(!send(&mut b, &payer, bh, ix(pid, user, Ix::Unstake(LAMPORTS_PER_SOL * 10))).await);
}
