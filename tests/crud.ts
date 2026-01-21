import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Crud } from "../target/types/crud";
import { assert } from "chai";

describe("crud", () => {
  const provider = anchor.AnchorProvider.local();
  anchor.setProvider(provider);
  const program = anchor.workspace.crud as Program<Crud>;
  const memoId = new anchor.BN(0);
  const title = "test";
  const message = "test_message";
  const newTitle = "new_test";
  const newMessage = "new_test_message";
  let crudPda: anchor.web3.PublicKey;

  before(async () => {
    [crudPda] = anchor.web3.PublicKey.findProgramAddressSync([Buffer.from("memo"), memoId.toArrayLike(Buffer, "le", 8)], program.programId);
  });

  it("should create a crud", async () => {
    await program.methods.createCrud(memoId, title, message).accounts({
      payer: provider.wallet.publicKey,
    }).rpc();
    const crudAccount = await program.account.crudAccount.fetch(crudPda);
    assert.equal(crudAccount.id.toString(), memoId.toString());
    assert.equal(crudAccount.title, title);
    assert.equal(crudAccount.message, message);
  });
  it("should update a crud", async () => {
    await program.methods.updateCrud(memoId, newTitle, newMessage).accounts({
      payer: provider.wallet.publicKey,
    }).rpc();
    const crudAccount = await program.account.crudAccount.fetch(crudPda);
    assert.equal(crudAccount.id.toString(), memoId.toString());
    assert.equal(crudAccount.title, newTitle);
    assert.equal(crudAccount.message, newMessage);
  });

  it("should delete a crud", async () => {
    await program.methods.deleteCrud(memoId).accounts({
      payer: provider.wallet.publicKey,
    }).rpc();
    try {
      const crudAccount = await program.account.crudAccount.fetch(crudPda);
      assert.fail("Crud account should not exist");
    } catch (error) {
      assert.include(error.message, "Account does not exist");
    }
  });
});
