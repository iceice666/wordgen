# wordgen

A fast, zero-dependency random word generator. Produces pronounceable pseudo-words using onset/nucleus/coda phoneme patterns.

## Usage

```
wordgen [count] [max_syllables]
```

| Argument        | Default | Description                          |
|-----------------|---------|--------------------------------------|
| `count`         | 10      | Number of words to generate          |
| `max_syllables` | 5       | Max syllables per word (clamped 1–5) |

## Examples

```sh
wordgen           # 10 words, up to 5 syllables
wordgen 20        # 20 words, up to 5 syllables
wordgen 20 2      # 20 words, up to 2 syllables
wordgen 20 1      # 20 single-syllable words
```

## Install

```sh
cargo install --path .
```

## Build

```sh
cargo build --release
```
