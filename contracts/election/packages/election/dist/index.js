import { Buffer } from "buffer";
import { Client as ContractClient, Spec as ContractSpec, } from '@stellar/stellar-sdk/contract';
// Export specific functions instead of wildcard export
export { Address, Keypair, Transaction, Operation, Networks, BASE_FEE } from '@stellar/stellar-sdk';
export * as contract from '@stellar/stellar-sdk/contract';
export * as rpc from '@stellar/stellar-sdk/rpc';
if (typeof window !== 'undefined') {
    //@ts-ignore Buffer exists
    window.Buffer = window.Buffer || Buffer;
}
export const networks = {
    testnet: {
        networkPassphrase: "Test SDF Network ; September 2015",
        contractId: "CDZJAUQ5WNIRMK3TBCMBNRLYVQYZPO2OQP7L6MUVUCPLCLQ4BHLFIMXD",
    }
};
export class Client extends ContractClient {
    options;
    static async deploy(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options) {
        return ContractClient.deploy(null, options);
    }
    constructor(options) {
        super(new ContractSpec(["AAAAAAAAAAAAAAAOcmVnaXN0ZXJfdm90ZXIAAAAAAAEAAAAAAAAACHZvdGVyX2lkAAAAEAAAAAA=",
            "AAAAAAAAAAAAAAAEdm90ZQAAAAIAAAAAAAAACHZvdGVyX2lkAAAAEAAAAAAAAAAJY2FuZGlkYXRlAAAAAAAAEAAAAAEAAAAB",
            "AAAAAAAAAAAAAAALZ2V0X3Jlc3VsdHMAAAAAAAAAAAEAAAPsAAAAEAAAAAQ="]), options);
        this.options = options;
    }
    fromJSON = {
        register_voter: (this.txFromJSON),
        vote: (this.txFromJSON),
        get_results: (this.txFromJSON)
    };
}
