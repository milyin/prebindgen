# Paired 16-row calls on the query merge

Positive means slower on develop. Parentheses give offsets modulo 64.

## 106 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 (16) | 0x1690 (16) | 0x1d30 (48) | 0x13930 (48) | 0x15060 (32) |
| develop | 0x154d | 0x2231 | 0x74740 | 0x8b0d0 (16) | 0x1680 (0) | 0x1d40 (0) | 0x73ae0 (32) | 0x8b620 (32) |

Loaded legacy SHA-256 `169b63753b5a846a3edfcac5cf88a070a0c18466491dda3899d285c3085cb462`

Loaded develop SHA-256 `3a92e04d8505b444db23ad020e720a4fc23361ab0aa783332a29c23eaafd2f48`

## 119 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 (32) | 0x1690 (16) | 0x1d30 (48) | 0x13940 (0) | 0x15070 (48) |
| develop | 0x154d | 0x2231 | 0x74790 | 0x8b120 (32) | 0x1680 (0) | 0x1d40 (0) | 0x73b30 (48) | 0x8b670 (48) |

Loaded legacy SHA-256 `beedcccc98aa3f2c7ce7116840def4841e2b4179c78de203a354e6df73ef9cb5`

Loaded develop SHA-256 `f80ea48b90a78d12ddf13f59d109125c73e0e158984b52246e5da8f70d5bd500`
