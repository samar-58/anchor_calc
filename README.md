# Anchor Calc

A Solana smart contract (program) that implements a simple on-chain calculator with persistent state storage. Built with the Anchor framework.

## Overview

This program allows users to create an account on the Solana blockchain that stores a numeric value. Users can then perform basic arithmetic operations on this stored value, with all changes persisted on-chain.

## Features

- **Initialize** - Create a new data account with an initial value
- **Double** - Multiply the stored value by 2
- **Halve** - Divide the stored value by 2
- **Add** - Add a number to the stored value
- **Subtract** - Subtract a number from the stored value

## Tech Stack

- **Rust** - Core smart contract language
- **Anchor Framework v0.31.1** - Solana program development framework
- **TypeScript** - Testing and client integration
- **Solana Web3.js** - Blockchain interactions

## Project Structure

```
.
├── programs/
│   └── anchor-calc/
│       └── src/
│           └── lib.rs       # Smart contract logic
├── tests/
│   └── anchor-calc.ts       # Integration tests
├── migrations/
│   └── deploy.ts            # Deployment script
├── Anchor.toml              # Anchor configuration
├── Cargo.toml               # Rust workspace config
└── package.json             # Node.js dependencies
```

## Prerequisites

- [Rust](https://rustup.rs/)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Anchor CLI](https://www.anchor-lang.com/docs/installation)
- [Node.js](https://nodejs.org/) (v16+)
- [Yarn](https://yarnpkg.com/)

## Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd anchor-calc
   ```

2. Install dependencies:
   ```bash
   yarn install
   ```

3. Build the program:
   ```bash
   anchor build
   ```

## Testing

Run the test suite:

```bash
anchor test
```

The tests cover all calculator operations in sequence:
1. Initialize account with value 10
2. Double to 20
3. Add 10 to get 30
4. Subtract 10 to get 20
5. Halve to get 10

## Deployment

Deploy to localnet:

```bash
anchor deploy
```

Deploy to devnet:

```bash
anchor deploy --provider.cluster devnet
```

## Program ID

```
wLh9wcJXXt9ienZ2cZmTca2iGQZcZY8jEZvcyPAkGq5
```

## Usage Example

```typescript
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AnchorCalc } from "../target/types/anchor_calc";

// Initialize with value 10
await program.methods
  .init(new anchor.BN(10))
  .accounts({
    dataAccount: dataAccountKeypair.publicKey,
    signer: provider.wallet.publicKey,
    systemProgram: anchor.web3.SystemProgram.programId,
  })
  .signers([dataAccountKeypair])
  .rpc();

// Double the value
await program.methods
  .double()
  .accounts({ dataAccount: dataAccountKeypair.publicKey })
  .rpc();

// Add 5 to the value
await program.methods
  .add(new anchor.BN(5))
  .accounts({ dataAccount: dataAccountKeypair.publicKey })
  .rpc();
```

## License

ISC
