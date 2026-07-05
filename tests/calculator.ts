import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Calculator } from "../target/types/calculator";

describe("calculator", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.calculator as Program<Calculator>;
  //const provider = anchor.getProvider();
  const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

  // Since calc_account isn't a PDA (no seeds), it's created from a fresh
  // keypair. We generate it here so both tests can reuse the same address.
  const calcAccount = anchor.web3.Keypair.generate();

  it("Initializes the account", async () => {
    const tx = await program.methods
      .initialize()
      .accounts({
        user: provider.wallet.publicKey,
        calcAccount: calcAccount.publicKey,
        //systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([calcAccount]) // required because calcAccount is a brand new keypair, not a PDA
      .rpc();

    console.log("Initialize tx signature:", tx);

    // Fetch it back to confirm it was actually created
    const account = await program.account.calResult.fetch(calcAccount.publicKey);
    console.log("Initial result:", account.result);
  });

  it("Adds two numbers", async () => {
    const tx = await program.methods
      .add(5, 10)
      .accounts({
        calcAcc: calcAccount.publicKey,
      })
      .rpc();

    console.log("Add tx signature:", tx);

    const account = await program.account.calResult.fetch(calcAccount.publicKey);
    console.log("Result after add:", account.result); // should print 15
  });

  it("Subtracts two numbers", async () => {
    const tx = await program.methods
      .sub(20, 8)
      .accounts({
        calcAcc: calcAccount.publicKey,
      })
      .rpc();

    console.log("Sub tx signature:", tx);

    const account = await program.account.calResult.fetch(calcAccount.publicKey);
    console.log("Result after sub:", account.result); // should print 12
  });
});