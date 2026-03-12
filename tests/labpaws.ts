import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";

describe("labpaws", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const program = anchor.workspace.Labpaws as Program<any>;
  const wallet = provider.wallet;

  it("initializes token config", async () => {
    const [tokenConfigPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("token_config")],
      program.programId
    );

    const [mintPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("mint")],
      program.programId
    );

    await program.methods
      .initializeToken({
        name: "LabPaws Token",
        symbol: "PAWS",
        uri: "https://example.com/metadata.json",
        decimals: 9,
        developmentFund: wallet.publicKey,
        animalWelfareFund: wallet.publicKey,
        researchFund: wallet.publicKey,
        taxRate: 200,
        maxSupply: new anchor.BN(1_000_000_000),
      })
      .accounts({
        tokenConfig: tokenConfigPda,
        mint: mintPda,
        authority: wallet.publicKey,
        payer: wallet.publicKey,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .rpc();

    const tokenConfig = await program.account.tokenConfig.fetch(tokenConfigPda);
    assert.equal(tokenConfig.taxRate, 200);
    assert.equal(tokenConfig.authority.toString(), wallet.publicKey.toString());
  });
});

