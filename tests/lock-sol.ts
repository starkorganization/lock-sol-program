import * as anchor from "@anchor-lang/core";
import { Program } from "@anchor-lang/core";
import { LockSol } from "../target/types/lock_sol";
import { expect } from "chai";
import {
    LAMPORTS_PER_SOL,
    PublicKey,
  } from "@solana/web3.js";

  
describe("lock-sol tests", () => {

    anchor.setProvider(anchor.AnchorProvider.local());
    const program = anchor.workspace.LockSol as Program<LockSol>;
    const provider = anchor.getProvider();
    

    it("Should setup the program ", () => {
        expect(program.programId).to.not.be.undefined;
        expect(provider.publicKey).to.not.be.undefined;
    });

    it("Should create a new lock account and deposit SOL", async () => {

        const signer = provider.wallet;
        const amount = new anchor.BN(1 * LAMPORTS_PER_SOL);

        const [ lockAccount ] = PublicKey.findProgramAddressSync(
            [Buffer.from("lock_account"), signer.publicKey.toBuffer()],
            program.programId
        );

        console.log("Lock account address", lockAccount.toBase58());

        const tx = await program.methods
        .depositSol(amount)
        .accounts({
            signer: signer.publicKey,
        })
        .rpc();

        const balance_pda = await provider.connection.getBalance(lockAccount);

        expect(tx).to.not.be.undefined
        expect(tx.length).to.be.greaterThan(80);
        expect(balance_pda).to.be.greaterThanOrEqual(amount.toNumber());
        

    });

    it("Should deposit SOL poviding amount as 0", async () => {

        const signer = provider.wallet;
        const amount = new anchor.BN(0 * LAMPORTS_PER_SOL);

        try {

            await program.methods
            .depositSol(amount)
            .accounts({
                signer: signer.publicKey,
            })
            .rpc();

        } catch (error) {
            
            expect(error.error.errorCode.code).to.equal("AmountMustBeGreaterThan0");
            
        }
    
    });

    it("Should withdraw SOL from the lock account", async () => {
        
        const signer = provider.wallet;
        const amount = new anchor.BN(1 * LAMPORTS_PER_SOL);
        const balance_signer_before = await provider.connection.getBalance(signer.publicKey);

        const [lockAccount] = PublicKey.findProgramAddressSync(
          [Buffer.from("lock_account"), signer.publicKey.toBuffer()],
          program.programId
        );
      
        const tx = await program.methods
        .withdrawSol(amount) 
        .accounts({ signer: signer.publicKey })
        .rpc();

        const balance_pda = await provider.connection.getBalance(lockAccount);
        const balance_signer = await provider.connection.getBalance(signer.publicKey);

        expect(tx).to.not.be.undefined;
        expect(tx.length).to.be.greaterThan(80);
        expect(balance_pda).to.be.lessThan(amount.toNumber());
        expect(balance_signer).to.be.greaterThan(balance_signer_before + amount.toNumber() - 6_000);
              
    });
    
}) 