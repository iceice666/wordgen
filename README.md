# wordgen

A fast, zero-dependency random word generator. Produces pronounceable pseudo-words using onset/nucleus/coda phoneme patterns.

## Usage

```sh
wordgen [COUNT] [SYLLABLES] [OPTIONS]
```

| Argument        | Default | Description                           |
|-----------------|---------|---------------------------------------|
| `COUNT`         | `10`    | Number of words to generate (`1-10000`) |
| `SYLLABLES`     | `2`     | Exact syllable count (`1-8`)          |

## Flags

| Flag | Description |
|------|-------------|
| `-c, --count N` | Number of words to generate |
| `-y, --syllables N` | Syllables per word |
| `-i, --ipa` | Show IPA pronunciation guide |
| `-l, --long` | Use longer/richer phoneme inventory |
| `-n, --number` | Prefix each output line with an index |
| `--seed N` | Fixed RNG seed for reproducible output |
| `-h, --help` | Show help |

## Examples

```sh
wordgen           # 10 words, 2 syllables each (short mode)
wordgen 20        # 20 words, 2 syllables each
wordgen --long 20 3  # longer phoneme inventory
wordgen 20 1      # 20 single-syllable words
wordgen 10 2 --ipa   # with IPA pronunciation
wordgen -c 15 -y 3 -n
wordgen --count 8 --syllables 2 --seed 42
```

## Install

```sh
cargo install --path .
```

## Build

```sh
cargo build --release
```
