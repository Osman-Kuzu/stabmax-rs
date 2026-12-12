# stabmax-rs

Softmax overflows when logits are large even though the final probabilities are small and well behaved.

```
cargo run --quiet
```

```
softmax: [0.0900, 0.2447, 0.6652]
```

The command exits successfully when the input passes the check.

```
cargo test
```

No third-party crates are used.

What is not built yet is in [ROADMAP.md](ROADMAP.md): batched tensors, temperature and masking options, and a streaming API.
