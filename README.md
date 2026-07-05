# calculator_anchor
# 🧮 Anchor Calculator

A simple calculator program built using the **Anchor Framework** on Solana. This project demonstrates how to create and update on-chain accounts by performing basic arithmetic operations.

## Features

- ➕ Addition
- ➖ Subtraction
- Stores the latest result in an on-chain account
- Logs the result using `msg!()`

## Tech Stack

- Rust
- Solana
- Anchor Framework

## Project Structure

```
programs/
└── calculator/
    ├── src/
    │   ├── instructions/
    │   │   ├── initialize.rs
    │   │   ├── add.rs
    │   │   └── subtract.rs
    │   ├── state/
    │   │   └── cal_result.rs
    │   └── lib.rs
```

## How It Works

1. Initialize a `CalResult` account.
2. Call the `add` instruction to add two numbers.
3. Call the `subtract` instruction to subtract two numbers.
4. The latest result is stored in the `CalResult` account and printed in the transaction logs.

## Example

Addition:

```
10 + 5 = 15
```

Subtraction:

```
10 - 5 = 5
```

## Build

```bash
anchor build
```

## Test

```bash
anchor test
```

## Deploy

```bash
anchor deploy
```

## Learning Objectives

This project demonstrates:

- Creating on-chain accounts with Anchor
- Using `#[derive(Accounts)]`
- Initializing accounts
- Reading and updating account data
- Writing instruction handlers
- Using `Context`
- Logging with `msg!()`

## Future Improvements

- Multiplication
- Division
- Modulus
- Operation history
- Access control (owner-only updates)

## License

MIT
