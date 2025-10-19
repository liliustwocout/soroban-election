# Soroban Election

A decentralized voting application built on Soroban (Stellar's smart contract platform) with a Svelte frontend.

## Project Structure

This repository uses the recommended structure for a Soroban project:
```text
.
├── contracts
│   └── hello_world
│       ├── src
│       │   ├── lib.rs
│       │   └── test.rs
│       └── Cargo.toml
├── soroban-frontend
│   └── src
│       └── components
│           └── Election.svelte
├── Cargo.toml
└── README.md
```

## Features

- **Voter Registration**: Register voters for the election
- **Voting System**: Cast votes for candidates
- **Results Display**: View real-time election results
- **Freighter Wallet Integration**: Connect with Freighter wallet for transaction signing
- **Svelte Frontend**: Modern, reactive user interface

## Getting Started

### Prerequisites

- [Freighter Wallet](https://www.freighter.app/) browser extension
- Node.js and npm
- Rust and Soroban CLI

### Installation

1. Clone the repository
2. Install dependencies:
   ```bash
   npm install
   ```
3. Build and deploy the contract
4. Start the frontend development server

### Usage

1. Install Freighter wallet extension
2. Connect your wallet
3. Register as a voter
4. Cast your vote
5. View election results

## Technology Stack

- **Smart Contract**: Soroban (Rust)
- **Frontend**: Svelte
- **Wallet**: Freighter
- **Network**: Stellar Testnet
