import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { expect } from "chai";
import { Staking } from "../target/types/staking";

const { LAMPORTS_PER_SOL, PublicKey } = anchor.web3;

describe("staking", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.staking as Program<Staking>;
  const user = provider.wallet.publicKey;

  const pda = (seed: string) =>
    PublicKey.findProgramAddressSync([Buffer.from(seed), user.toBuffer()], program.programId)[0];
  const stakePda = pda("stake");
  const vaultPda = pda("vault");
  const amount = new anchor.BN(LAMPORTS_PER_SOL);
  const vaultBalance = () => provider.connection.getBalance(vaultPda);

  it("init", async () => {
    await program.methods.init().accounts({ user }).rpc();
    const s = await program.account.stakeAccount.fetch(stakePda);
    expect(s.owner.toBase58()).to.equal(user.toBase58());
    expect(s.amount.toNumber()).to.equal(0);
  });

  it("stake (user signs transfer)", async () => {
    await program.methods.stake(amount).accounts({ user }).rpc();
    expect(await vaultBalance()).to.equal(LAMPORTS_PER_SOL);
    expect((await program.account.stakeAccount.fetch(stakePda)).amount.eq(amount)).to.be.true;
  });

  it("claim_points", async () => {
    await new Promise((r) => setTimeout(r, 3000));
    await program.methods.claimPoints().accounts({ user }).rpc();
    expect((await program.account.stakeAccount.fetch(stakePda)).points.toNumber()).to.be.greaterThan(0);
  });

  it("unstake (PDA signs transfer)", async () => {
    await program.methods.unstake(amount.divn(2)).accounts({ user }).rpc();
    expect(await vaultBalance()).to.equal(LAMPORTS_PER_SOL / 2);
    expect((await program.account.stakeAccount.fetch(stakePda)).amount.toNumber()).to.equal(LAMPORTS_PER_SOL / 2);
  });

  it("rejects over-unstake", async () => {
    try {
      await program.methods.unstake(amount.muln(10)).accounts({ user }).rpc();
      expect.fail("should have failed");
    } catch (e: any) {
      expect(e.error?.errorCode?.code).to.equal("Insufficient");
    }
  });
});
