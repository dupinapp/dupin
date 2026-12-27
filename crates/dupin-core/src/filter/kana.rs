use super::{Fuzzy, IndexedText, Match, Matcher, Scorer, fuzzy};

pub(super) struct Kana;

impl Matcher for Kana {
    fn name(&self) -> &'static str {
        "builtin.kana"
    }

    fn score(&self, query: &str, text: &str) -> Option<Match> {
        self.scorer(query)(&IndexedText::from(text))
    }

    fn scorer<'a>(&'a self, query: &'a str) -> Scorer<'a> {
        let mut direct = Fuzzy.scorer(query);
        let kana = has_kana(query);
        let reading = romaji(query.trim()).0.to_lowercase();
        let prepared = fuzzy::Query::new(&reading);
        let width = reading.chars().count();
        let mut scratch = fuzzy::Scratch::default();
        Box::new(move |text| {
            let original = direct(text);
            let title = text.as_str();
            let converted = has_kana(title).then(|| romaji(title));
            if !kana && converted.is_none() {
                return original.or_else(|| typo(&reading, title));
            }
            let name = converted.as_ref().map_or(title, |(name, _)| name.as_str());
            let folded: String = name
                .chars()
                .map(|c| c.to_lowercase().next().unwrap_or(c))
                .collect();
            let Some(start) = folded.char_indices().enumerate().position(|(i, (byte, _))| {
                (i == 0
                    || converted
                        .as_ref()
                        .is_none_or(|(_, indices)| indices[i] != indices[i - 1]))
                    && folded[byte..].starts_with(&reading)
            }) else {
                return original.or_else(|| typo(&reading, &folded));
            };
            let indexed = converted.as_ref().map(|_| fuzzy::Name::new(name));
            let Some(score) = fuzzy::score_only(
                prepared.as_ref()?,
                indexed.as_ref().unwrap_or(&text.name),
                &mut scratch,
            ) else {
                return original;
            };
            let positions = match converted {
                Some((_, indices)) => indices[start].start..indices[start + width - 1].end,
                None => start..start + width,
            };
            let found = Match {
                score: score - 1,
                positions: positions.collect(),
            };
            original.into_iter().chain([found]).max_by_key(|m| m.score)
        })
    }
}

fn typo(query: &str, title: &str) -> Option<Match> {
    if !(5..=32).contains(&query.len())
        || query.len() != title.len()
        || !query.bytes().all(|b| b.is_ascii_alphabetic())
        || !title.bytes().all(|b| b.is_ascii_alphabetic())
    {
        return None;
    }
    let a = query.as_bytes();
    let b = title.as_bytes();
    let mut differences = (0..a.len()).filter(|&i| !a[i].eq_ignore_ascii_case(&b[i]));
    let first = differences.next()?;
    if first == 0 {
        return None;
    }
    if let Some(second) = differences.next()
        && (second != first + 1
            || differences.next().is_some()
            || !a[first].eq_ignore_ascii_case(&b[second])
            || !a[second].eq_ignore_ascii_case(&b[first]))
    {
        return None;
    }
    Some(Match {
        score: -2048,
        positions: Vec::new(),
    })
}

fn has_kana(text: &str) -> bool {
    !text.is_ascii() && text.chars().any(|c| matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヶ'))
}

fn hiragana(ch: char) -> char {
    if ('ァ'..='ヶ').contains(&ch) {
        char::from_u32(ch as u32 - 0x60).unwrap()
    } else {
        ch
    }
}

fn romaji(text: &str) -> (String, Vec<std::ops::Range<usize>>) {
    let mut out = String::new();
    let mut indices = Vec::new();
    let mut chars = text.chars().map(hiragana).enumerate().peekable();
    while let Some((i, ch)) = chars.next() {
        let next = chars.peek().map(|&(_, c)| c);
        let start = out.len();
        let mut end = i + 1;
        if ch == 'っ'
            && let Some(c) = next.and_then(syllable).and_then(|s| s.chars().next())
            && !"aeioun".contains(c)
        {
            out.push(c);
        } else if ch == 'ー'
            && let Some(vowel @ ('a' | 'i' | 'u' | 'e' | 'o')) = out.chars().next_back()
        {
            out.push(vowel);
        } else if let Some(s) = syllable(ch) {
            if let Some(pair) = next.and_then(|small| combined(s, small)) {
                out.push_str(pair);
                chars.next();
                end += 1;
            } else {
                out.push_str(s);
            }
        } else {
            out.push(ch);
        }
        indices.extend(std::iter::repeat_n(i..end, out[start..].chars().count()));
    }
    (out, indices)
}

fn syllable(ch: char) -> Option<&'static str> {
    Some(match ch {
        'あ' | 'ぁ' => "a",
        'い' | 'ぃ' => "i",
        'う' | 'ぅ' => "u",
        'え' | 'ぇ' => "e",
        'お' | 'ぉ' => "o",
        'か' => "ka",
        'き' => "ki",
        'く' => "ku",
        'け' => "ke",
        'こ' => "ko",
        'が' => "ga",
        'ぎ' => "gi",
        'ぐ' => "gu",
        'げ' => "ge",
        'ご' => "go",
        'さ' => "sa",
        'し' => "shi",
        'す' => "su",
        'せ' => "se",
        'そ' => "so",
        'ざ' => "za",
        'じ' | 'ぢ' => "ji",
        'ず' | 'づ' => "zu",
        'ぜ' => "ze",
        'ぞ' => "zo",
        'た' => "ta",
        'ち' => "chi",
        'つ' => "tsu",
        'て' => "te",
        'と' => "to",
        'だ' => "da",
        'で' => "de",
        'ど' => "do",
        'な' => "na",
        'に' => "ni",
        'ぬ' => "nu",
        'ね' => "ne",
        'の' => "no",
        'は' => "ha",
        'ひ' => "hi",
        'ふ' => "fu",
        'へ' => "he",
        'ほ' => "ho",
        'ば' => "ba",
        'び' => "bi",
        'ぶ' => "bu",
        'べ' => "be",
        'ぼ' => "bo",
        'ぱ' => "pa",
        'ぴ' => "pi",
        'ぷ' => "pu",
        'ぺ' => "pe",
        'ぽ' => "po",
        'ま' => "ma",
        'み' => "mi",
        'む' => "mu",
        'め' => "me",
        'も' => "mo",
        'や' | 'ゃ' => "ya",
        'ゆ' | 'ゅ' => "yu",
        'よ' | 'ょ' => "yo",
        'ら' => "ra",
        'り' => "ri",
        'る' => "ru",
        'れ' => "re",
        'ろ' => "ro",
        'わ' => "wa",
        'を' => "wo",
        'ん' => "n",
        'ゔ' => "vu",
        _ => return None,
    })
}

fn combined(base: &str, small: char) -> Option<&'static str> {
    Some(match (base, small) {
        ("ki", 'ゃ') => "kya",
        ("ki", 'ゅ') => "kyu",
        ("ki", 'ょ') => "kyo",
        ("gi", 'ゃ') => "gya",
        ("gi", 'ゅ') => "gyu",
        ("gi", 'ょ') => "gyo",
        ("shi", 'ゃ') => "sha",
        ("shi", 'ゅ') => "shu",
        ("shi", 'ょ') => "sho",
        ("ji", 'ゃ') => "ja",
        ("ji", 'ゅ') => "ju",
        ("ji", 'ょ') => "jo",
        ("chi", 'ゃ') => "cha",
        ("chi", 'ゅ') => "chu",
        ("chi", 'ょ') => "cho",
        ("ni", 'ゃ') => "nya",
        ("ni", 'ゅ') => "nyu",
        ("ni", 'ょ') => "nyo",
        ("hi", 'ゃ') => "hya",
        ("hi", 'ゅ') => "hyu",
        ("hi", 'ょ') => "hyo",
        ("bi", 'ゃ') => "bya",
        ("bi", 'ゅ') => "byu",
        ("bi", 'ょ') => "byo",
        ("pi", 'ゃ') => "pya",
        ("pi", 'ゅ') => "pyu",
        ("pi", 'ょ') => "pyo",
        ("mi", 'ゃ') => "mya",
        ("mi", 'ゅ') => "myu",
        ("mi", 'ょ') => "myo",
        ("ri", 'ゃ') => "rya",
        ("ri", 'ゅ') => "ryu",
        ("ri", 'ょ') => "ryo",
        ("shi", 'ぇ') => "she",
        ("chi", 'ぇ') => "che",
        ("ji", 'ぇ') => "je",
        ("te", 'ぃ') => "ti",
        ("de", 'ぃ') => "di",
        ("fu", 'ぁ') => "fa",
        ("fu", 'ぃ') => "fi",
        ("fu", 'ぇ') => "fe",
        ("fu", 'ぉ') => "fo",
        ("u", 'ぃ') => "wi",
        ("u", 'ぇ') => "we",
        ("u", 'ぉ') => "wo",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_highlight_original_characters() {
        let matcher = crate::filter::Filters::native().matcher("builtin.kana").unwrap();
        for (query, title, expected) in [
            ("かめら", "カメラ", vec![0, 1, 2]),
            ("カメラ", "kamera", vec![0, 1, 2, 3, 4, 5]),
            ("かmeラ", "📷カメラ", vec![1, 2, 3]),
            ("Tokyoしゃ", "Tokyoシャ", (0..7).collect()),
            ("kyatto", "キャット", vec![0, 1, 2, 3]),
            ("meemo", "めーも", vec![0, 1, 2]),
            ("safari", "サファリ", vec![0, 1, 2, 3]),
            ("あ", "カア", vec![1]),
        ] {
            let found = matcher.score(query, title).unwrap();
            assert_eq!(found.positions, expected, "{query} / {title}");
            assert_eq!(matcher.scorer(query)(&IndexedText::from(title)), Some(found));
        }
    }

    #[test]
    fn ordinary_fuzzy_matches_keep_their_scores_and_typos_are_last() {
        for query in ["saf", "sri", "Safari"] {
            assert_eq!(Kana.score(query, "Safari"), Fuzzy.score(query, "Safari"));
        }
        for query in ["safrai", "safori"] {
            let found = Kana.score(query, "Safari").unwrap();
            assert!(found.score + crate::history::MAX_BOOST < Kana.score("sri", "Safari").unwrap().score);
            assert!(found.positions.is_empty());
        }
        for (query, title) in [
            ("maos", "Maps"),
            ("xafari", "Safari"),
            ("saxori", "Safari"),
            ("saf4ri", "Safari"),
            ("", "カメラ"),
            ("あ", "カ"),
        ] {
            assert_eq!(Kana.score(query, title), None);
        }
    }
}
