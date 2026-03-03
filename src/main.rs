use std::env;
use std::process;

const ONSETS_SIMPLE: &[(&str, &str)] = &[
    ("b", "b"),
    ("c", "k"),
    ("d", "d"),
    ("f", "f"),
    ("g", "g"),
    ("h", "h"),
    ("j", "dʒ"),
    ("k", "k"),
    ("l", "l"),
    ("m", "m"),
    ("n", "n"),
    ("p", "p"),
    ("r", "r"),
    ("s", "s"),
    ("t", "t"),
    ("v", "v"),
    ("w", "w"),
    ("y", "j"),
];

const NUCLEI_SIMPLE: &[(&str, &str)] =
    &[("a", "æ"), ("e", "ɛ"), ("i", "ɪ"), ("o", "ɒ"), ("u", "ʌ")];

const CODAS_SIMPLE: &[(&str, &str)] = &[
    ("", ""),
    ("", ""),
    ("", ""),
    ("b", "b"),
    ("d", "d"),
    ("f", "f"),
    ("g", "g"),
    ("k", "k"),
    ("l", "l"),
    ("m", "m"),
    ("n", "n"),
    ("p", "p"),
    ("r", "r"),
    ("s", "s"),
    ("t", "t"),
];

const ONSETS: &[(&str, &str)] = &[
    ("b", "b"),
    ("bl", "bl"),
    ("br", "br"),
    ("c", "k"),
    ("ch", "tʃ"),
    ("cl", "kl"),
    ("cr", "kr"),
    ("d", "d"),
    ("dr", "dr"),
    ("f", "f"),
    ("fl", "fl"),
    ("fr", "fr"),
    ("g", "g"),
    ("gl", "gl"),
    ("gr", "gr"),
    ("h", "h"),
    ("j", "dʒ"),
    ("k", "k"),
    ("kl", "kl"),
    ("kn", "n"),
    ("kr", "kr"),
    ("l", "l"),
    ("m", "m"),
    ("n", "n"),
    ("p", "p"),
    ("pl", "pl"),
    ("pr", "pr"),
    ("qu", "kw"),
    ("r", "r"),
    ("s", "s"),
    ("sc", "sk"),
    ("sk", "sk"),
    ("sl", "sl"),
    ("sm", "sm"),
    ("sn", "sn"),
    ("sp", "sp"),
    ("st", "st"),
    ("str", "str"),
    ("sw", "sw"),
    ("t", "t"),
    ("th", "θ"),
    ("tr", "tr"),
    ("tw", "tw"),
    ("v", "v"),
    ("w", "w"),
    ("wh", "w"),
    ("y", "j"),
    ("z", "z"),
];

const NUCLEI: &[(&str, &str)] = &[
    ("a", "æ"),
    ("ai", "eɪ"),
    ("au", "ɔː"),
    ("aw", "ɔː"),
    ("ay", "eɪ"),
    ("e", "ɛ"),
    ("ea", "iː"),
    ("ee", "iː"),
    ("ei", "eɪ"),
    ("eu", "juː"),
    ("ew", "juː"),
    ("ey", "eɪ"),
    ("i", "ɪ"),
    ("ie", "aɪ"),
    ("o", "ɒ"),
    ("oa", "oʊ"),
    ("oe", "oʊ"),
    ("oi", "ɔɪ"),
    ("oo", "uː"),
    ("ou", "aʊ"),
    ("ow", "oʊ"),
    ("oy", "ɔɪ"),
    ("u", "ʌ"),
    ("ue", "uː"),
    ("ui", "uː"),
    ("uy", "aɪ"),
];

const CODAS: &[(&str, &str)] = &[
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("", ""),
    ("b", "b"),
    ("ch", "tʃ"),
    ("ck", "k"),
    ("d", "d"),
    ("f", "f"),
    ("g", "g"),
    ("k", "k"),
    ("l", "l"),
    ("ld", "ld"),
    ("ll", "l"),
    ("lm", "lm"),
    ("lp", "lp"),
    ("lt", "lt"),
    ("m", "m"),
    ("mp", "mp"),
    ("n", "n"),
    ("nd", "nd"),
    ("ng", "ŋ"),
    ("nk", "ŋk"),
    ("nt", "nt"),
    ("p", "p"),
    ("r", "r"),
    ("rd", "rd"),
    ("rk", "rk"),
    ("rm", "rm"),
    ("rn", "rn"),
    ("rt", "rt"),
    ("s", "s"),
    ("sh", "ʃ"),
    ("sk", "sk"),
    ("ss", "s"),
    ("st", "st"),
    ("t", "t"),
    ("th", "θ"),
    ("x", "ks"),
];

fn random_u64(state: &mut u64) -> u64 {
    // xorshift64 — no external deps needed
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn pick<'a>(slice: &[(&'a str, &'a str)], state: &mut u64) -> (&'a str, &'a str) {
    let idx = random_u64(state) as usize % slice.len();
    (slice[idx].0, slice[idx].1)
}

fn syllable(state: &mut u64, simple: bool) -> (String, String) {
    let (onset, onset_ipa) = pick(if simple { ONSETS_SIMPLE } else { ONSETS }, state);
    let (nucleus, nucleus_ipa) = pick(if simple { NUCLEI_SIMPLE } else { NUCLEI }, state);
    let (coda, coda_ipa) = pick(if simple { CODAS_SIMPLE } else { CODAS }, state);
    (
        format!("{onset}{nucleus}{coda}"),
        format!("{onset_ipa}{nucleus_ipa}{coda_ipa}"),
    )
}

fn word(syllables: usize, state: &mut u64, simple: bool) -> (String, String) {
    let mut word = String::new();
    let mut ipa = String::new();
    for i in 0..syllables {
        let (w, i_pa) = syllable(state, simple);
        word.push_str(&w);
        ipa.push_str(&i_pa);
        if i < syllables - 1 {
            ipa.push(' ');
        }
    }
    (word, ipa)
}

fn seed() -> u64 {
    // Mix time + pointer address for a cheap seed without dependencies
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64;
    let p = &t as *const u64 as u64;
    t.wrapping_mul(6364136223846793005)
        .wrapping_add(p ^ 0xdeadbeef_cafebabe)
}

fn print_help() {
    println!("wordgen — random pronounceable word generator");
    println!();
    println!("USAGE:");
    println!("  wordgen [COUNT] [SYLLABLES] [OPTIONS]");
    println!();
    println!("POSITIONAL ARGS:");
    println!("  COUNT      Number of words to generate (default: 10, range: 1-10_000)");
    println!("  SYLLABLES  Syllables per word (default: 2, range: 1-8)");
    println!();
    println!("OPTIONS:");
    println!("  -c, --count N       Number of words to generate");
    println!("  -y, --syllables N   Syllables per word");
    println!("  -i, --ipa           Show IPA pronunciation guide");
    println!("  -l, --long          Use longer, richer phoneme inventory");
    println!("  -n, --number        Prefix each line with an index");
    println!("      --seed N        Use a fixed seed (reproducible output)");
    println!("  -h, --help          Show this help");
    println!();
    println!("EXAMPLES:");
    println!("  wordgen");
    println!("  wordgen 20 3 --ipa");
    println!("  wordgen --long --count 20 --syllables 3");
    println!("  wordgen --count 30 --syllables 1 --number");
    println!("  wordgen 10 --seed 42");
}

#[derive(Debug, Clone)]
struct Config {
    count: usize,
    syllables: usize,
    show_ipa: bool,
    simple: bool,
    numbered: bool,
    seed: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            count: 10,
            syllables: 2,
            show_ipa: false,
            simple: true,
            numbered: false,
            seed: None,
        }
    }
}

fn parse_count(raw: &str) -> Result<usize, String> {
    let value = raw
        .parse::<usize>()
        .map_err(|_| format!("invalid count `{raw}`: expected a positive integer"))?;
    if (1..=10_000).contains(&value) {
        Ok(value)
    } else {
        Err(format!("count `{value}` is out of range (1-10_000)"))
    }
}

fn parse_syllables(raw: &str) -> Result<usize, String> {
    let value = raw
        .parse::<usize>()
        .map_err(|_| format!("invalid syllables `{raw}`: expected an integer from 1 to 8"))?;
    if (1..=8).contains(&value) {
        Ok(value)
    } else {
        Err(format!("syllables `{value}` is out of range (1-8)"))
    }
}

fn parse_seed(raw: &str) -> Result<u64, String> {
    raw.parse::<u64>()
        .map_err(|_| format!("invalid seed `{raw}`: expected a non-negative integer"))
}

fn parse_args(args: &[String]) -> Result<Option<Config>, String> {
    let mut config = Config::default();
    let mut positional = Vec::new();
    let mut count_set = false;
    let mut syllables_set = false;

    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "-i" | "--ipa" => config.show_ipa = true,
            "-l" | "--long" => config.simple = false,
            "-n" | "--number" => config.numbered = true,
            "-c" | "--count" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| format!("missing value for `{arg}`"))?;
                config.count = parse_count(value)?;
                count_set = true;
            }
            "-y" | "--syllables" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| format!("missing value for `{arg}`"))?;
                config.syllables = parse_syllables(value)?;
                syllables_set = true;
            }
            "--seed" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for `--seed`".to_owned())?;
                config.seed = Some(parse_seed(value)?);
            }
            _ if arg.starts_with("--count=") => {
                let (_, value) = arg
                    .split_once('=')
                    .ok_or_else(|| "invalid --count format".to_owned())?;
                config.count = parse_count(value)?;
                count_set = true;
            }
            _ if arg.starts_with("--syllables=") => {
                let (_, value) = arg
                    .split_once('=')
                    .ok_or_else(|| "invalid --syllables format".to_owned())?;
                config.syllables = parse_syllables(value)?;
                syllables_set = true;
            }
            _ if arg.starts_with("--seed=") => {
                let (_, value) = arg
                    .split_once('=')
                    .ok_or_else(|| "invalid --seed format".to_owned())?;
                config.seed = Some(parse_seed(value)?);
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option `{arg}`")),
            _ => positional.push(arg.clone()),
        }
        i += 1;
    }

    if !count_set {
        if let Some(raw_count) = positional.first() {
            config.count = parse_count(raw_count)?;
        }
    }

    if !syllables_set {
        if let Some(raw_syllables) = positional.get(1) {
            config.syllables = parse_syllables(raw_syllables)?;
        }
    }

    if positional.len() > 2 {
        return Err(
            "too many positional arguments; expected at most COUNT and SYLLABLES".to_owned(),
        );
    }

    Ok(Some(config))
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = match parse_args(&args) {
        Ok(Some(config)) => config,
        Ok(None) => {
            print_help();
            return;
        }
        Err(err) => {
            eprintln!("Error: {err}");
            eprintln!("Run `wordgen --help` for usage.");
            process::exit(2);
        }
    };

    let mut state = config.seed.unwrap_or_else(seed);
    for _ in 0..16 {
        random_u64(&mut state);
    }

    let mut output = Vec::with_capacity(config.count);
    for _ in 0..config.count {
        output.push(word(config.syllables, &mut state, config.simple));
    }

    if config.show_ipa {
        let word_width = output.iter().map(|(word, _)| word.len()).max().unwrap_or(0);
        for (idx, (word, ipa)) in output.iter().enumerate() {
            if config.numbered {
                println!(
                    "{:>3}. {:<width$}  /{}/",
                    idx + 1,
                    word,
                    ipa,
                    width = word_width
                );
            } else {
                println!("{:<width$}  /{}/", word, ipa, width = word_width);
            }
        }
    } else {
        for (idx, (word, _)) in output.iter().enumerate() {
            if config.numbered {
                println!("{:>3}. {}", idx + 1, word);
            } else {
                println!("{}", word);
            }
        }
    }
}
