import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AnchorCalc } from "../target/types/anchor_calc";
import { assert } from "chai";

describe("anchor-calc", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  let newAccount = anchor.web3.Keypair.generate();
  const program = anchor.workspace.anchorCalc as Program<AnchorCalc>;

  it("Is initialized!", async () => {
   const tx = await program.methods
   .init(10)
   .accounts({
    signer: anchor.getProvider().wallet.publicKey,
    account: newAccount.publicKey,
   })
   .signers([newAccount])
   .rpc();
   console.log("Your transaction signature", tx);
  let account = await program.account.dataAccount.fetch(newAccount.publicKey);
   assert(account.num == 10);
  });

  it("Is doubled!", async () => {
   const tx = await program.methods
   .double()
   .accounts({
    signer: anchor.getProvider().wallet.publicKey,
    account: newAccount.publicKey,
   })
   .rpc();
   console.log("Your transaction signature", tx);
  let account = await program.account.dataAccount.fetch(newAccount.publicKey);
   assert(account.num == 20);
  });

  it("Is added!", async () => {
   const tx = await program.methods
   .add(10)
   .accounts({
    signer: anchor.getProvider().wallet.publicKey,
    account: newAccount.publicKey,
   })
   .rpc();
   console.log("Your transaction signature", tx);
  let account = await program.account.dataAccount.fetch(newAccount.publicKey);
   assert(account.num == 30);
  });

  it("Is subtracted!", async () => {
   const tx = await program.methods
   .sub(10)
   .accounts({
    signer: anchor.getProvider().wallet.publicKey,
    account: newAccount.publicKey,
   })
   .rpc();
   console.log("Your transaction signature", tx);
   let account = await program.account.dataAccount.fetch(newAccount.publicKey);
   assert(account.num == 20);
  });
  
  it("Is halved!", async () => {
   const tx = await program.methods
   .half()
   .accounts({
    signer: anchor.getProvider().wallet.publicKey,
    account: newAccount.publicKey,
   })
   .rpc();
   console.log("Your transaction signature", tx);
   let account = await program.account.dataAccount.fetch(newAccount.publicKey);
   assert(account.num == 10);
  });
});
