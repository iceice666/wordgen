use std::env;

// Building blocks for plausible-sounding words
const ONSETS: &[&str] = &[
    "b", "bl", "br", "c", "ch", "cl", "cr", "d", "dr", "f", "fl", "fr", "g", "gl", "gr", "h",
    "j", "k", "kl", "kn", "kr", "l", "m", "n", "p", "pl", "pr", "qu", "r", "s", "sc", "sk",
    "sl", "sm", "sn", "sp", "st", "str", "sw", "t", "th", "tr", "tw", "v", "w", "wh", "y", "z",
];

const NUCLEI: &[&str] = &[
    "a", "ai", "au", "aw", "ay", "e", "ea", "ee", "ei", "eu", "ew", "ey", "i", "ie", "o", "oa",
    "oe", "oi", "oo", "ou", "ow", "oy", "u", "ue", "ui", "uy",
];

const CODAS: &[&str] = &[
    "", "", "", // empty coda is common
    "b", "ch", "ck", "d", "f", "g", "k", "l", "ld", "lk", "ll", "lm", "lp", "lt", "lth", "m",
    "mb", "mp", "n", "nd", "ng", "nk", "nt", "p", "r", "rb", "rd", "rk", "rl", "rm", "rn", "rp",
    "rt", "s", "sh", "sk", "sp", "ss", "st", "t", "th", "x",
];

fn random_u64(state: &mut u64) -> u64 {
    // xorshift64 — no external deps needed
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn pick<'a>(slice: &[&'a str], state: &mut u64) -> &'a str {
    slice[random_u64(state) as usize % slice.len()]
}

fn syllable(state: &mut u64) -> String {
    let onset = pick(ONSETS, state);
    let nucleus = pick(NUCLEI, state);
    let coda = pick(CODAS, state);
    format!("{onset}{nucleus}{coda}")
}

fn word(syllables: usize, state: &mut u64) -> String {
    (0..syllables).map(|_| syllable(state)).collect()
}

fn seed() -> u64 {
    // Mix time + pointer address for a cheap seed without dependencies
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64;
    let p = &t as *const u64 as u64;
    t.wrapping_mul(6364136223846793005).wrapping_add(p ^ 0xdeadbeef_cafebabe)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let count: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
    let max_syllables: usize = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5)
        .clamp(1, 5);

    let mut state = seed();
    for _ in 0..16 {
        random_u64(&mut state);
    }

    for _ in 0..count {
        let syllable_count = (random_u64(&mut state) as usize % max_syllables) + 1;
        println!("{}", word(syllable_count, &mut state));
    }
}
