# stabmax-rs

Softmax overflows when logits are large even though the final probabilities are small and well behaved.

```
cargo run --quiet
```

```
softmax: [0.0900, 0.2447, 0.6652]
```

## How it works

stabmax-rs subtracts the largest logit before calculating exponentials. It then divides each exponential by their sum and prints probabilities that remain ordered without overflowing on the large values in the example.

```
cargo test
```

No third-party crates are used.

Further work is tracked in [ROADMAP.md](ROADMAP.md).
