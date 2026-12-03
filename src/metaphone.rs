use std::convert::Infallible;

/*
 * Licensed to the Apache Software Foundation (ASF) under one or more
 * contributor license agreements.  See the NOTICE file distributed with
 * this work for additional information regarding copyright ownership.
 * The ASF licenses this file to You under the Apache License, Version 2.0
 * (the "License"); you may not use this file except in compliance with
 * the License.  You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
use serde::{Deserialize, Serialize};

use crate::helper::is_vowel;
use crate::Encoder;

const FRONTV: &str = "EIY";
const VARSON: &str = "CSPTG";

/// This is the [Metaphone] implementation of [Encoder].
///
/// It takes a maximum code length for the `new` constructor and has
/// a [Default] implementation with a maximum code length of 4.
///
/// # Example
///
/// ```rust
/// # fn main() -> anyhow::Result<()> {
/// use rphonetic::{Encoder, Metaphone};
/// let metaphone = Metaphone::default();
///
/// assert_eq!(metaphone.encode("Joanne")?, "JN");
/// #   Ok(())
/// # }
/// ```
#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Metaphone {
    max_code_length: Option<usize>,
}

impl Metaphone {
    /// Construct a new [Metaphone] with the maximum code length provided.
    ///
    /// # Parameter
    ///
    /// * `max_code_length`: the maximum code length. If you provide [Option::None]
    ///   then the resulting code can be of any length.
    pub fn new(max_code_length: Option<usize>) -> Self {
        Self { max_code_length }
    }

    fn is_vowel(text: &str, index: usize) -> bool {
        let ch = text.chars().nth(index).map(|c| c.to_ascii_lowercase());
        is_vowel(ch, false)
    }

    fn is_previous_char(text: &str, index: usize, ch: char) -> bool {
        index > 0 && text.chars().nth(index - 1) == Some(ch)
    }

    fn is_next_char(text: &str, index: usize, ch: char) -> bool {
        text.chars().nth(index + 1) == Some(ch)
    }

    fn region_match(text: &str, index: usize, test: &str) -> bool {
        index + test.len() - 1 < text.len() && text[index..].starts_with(test)
    }

    fn is_last_char(wdsz: usize, n: usize) -> bool {
        n + 1 == wdsz
    }
}

/// [Default] implementation with a `max_code_length` of 4.
impl Default for Metaphone {
    fn default() -> Self {
        Self {
            max_code_length: Some(4),
        }
    }
}

impl Encoder for Metaphone {
    type Error = Infallible;

    fn encode(&self, value: &str) -> Result<String, Self::Error> {
        let inwd = value.to_uppercase();

        if inwd.len() == 1 {
            return Ok(inwd);
        }

        let mut local = String::with_capacity(40);
        let mut code = String::with_capacity(10);

        let mut iterator = inwd.chars().peekable();
        match iterator.next() {
            Some('K' | 'G' | 'P') => {
                if iterator.peek() == Some(&'N') {
                    local.push_str(&inwd[1..]);
                } else {
                    local.push_str(&inwd);
                }
            }
            Some('A') => {
                if iterator.peek() == Some(&'E') {
                    local.push_str(&inwd[1..]);
                } else {
                    local.push_str(&inwd);
                }
            }
            Some('W') => match iterator.peek() {
                Some('R') => local.push_str(&inwd[1..]),
                Some('H') => {
                    local.push('W');
                    local.push_str(&inwd[2..]);
                }
                _ => local.push_str(&inwd),
            },
            Some('X') => {
                local.push('S');
                local.push_str(&inwd[1..]);
            }
            _ => local.push_str(&inwd),
        }

        let wdsz = local.len();

        let mut skip = 0;
        for (index, symb) in local.chars().enumerate() {
            if skip == 0 {
                // Don't stop if max_length is `None`
                if self
                    .max_code_length
                    .map(|v| code.len() == v)
                    .unwrap_or(false)
                {
                    break;
                }
                if symb == 'C' || !Metaphone::is_previous_char(&local, index, symb) {
                    match symb {
                        'A' | 'E' | 'I' | 'O' | 'U' if index == 0 => {
                            code.push(symb);
                        }
                        'B' if (!Metaphone::is_previous_char(&local, index, 'M')
                            || !Metaphone::is_last_char(wdsz, index)) =>
                        {
                            code.push(symb);
                        }
                        'C' => {
                            let next = local.chars().nth(index + 1);
                            if Metaphone::is_previous_char(&local, index, 'S')
                                && !Metaphone::is_last_char(wdsz, index)
                                && next.map(|ch| FRONTV.contains(ch)) == Some(true)
                            {
                                // Doing nothing
                            } else if Metaphone::region_match(&local, index, "CIA") {
                                code.push('X');
                            } else if !Metaphone::is_last_char(wdsz, index)
                                && next.map(|ch| FRONTV.contains(ch)) == Some(true)
                            {
                                code.push('S');
                            } else if Metaphone::is_previous_char(&local, index, 'S')
                                && Metaphone::is_next_char(&local, index, 'H')
                            {
                                code.push('K');
                            } else if Metaphone::is_next_char(&local, index, 'H') {
                                if index == 0 && wdsz >= 3 && Metaphone::is_vowel(&local, 2) {
                                    code.push('K');
                                } else {
                                    code.push('X');
                                }
                            } else {
                                code.push('K');
                            }
                        }
                        'D' => {
                            if !Metaphone::is_last_char(wdsz, index + 1)
                                && Metaphone::is_next_char(&local, index, 'G')
                                && local.chars().nth(index + 2).map(|ch| FRONTV.contains(ch))
                                    == Some(true)
                            {
                                code.push('J');
                                skip = 2;
                            } else {
                                code.push('T');
                            }
                        }
                        'G' => {
                            if (Metaphone::is_last_char(wdsz, index + 1)
                                && Metaphone::is_next_char(&local, index, 'H'))
                                || (!Metaphone::is_last_char(wdsz, index + 1)
                                    && Metaphone::is_next_char(&local, index, 'H')
                                    && !Metaphone::is_vowel(&local, index + 2))
                                || (index > 0
                                    && (Metaphone::region_match(&local, index, "GN")
                                        || Metaphone::region_match(&local, index, "GNED")))
                            {
                                // Doing nothing
                            } else {
                                if !Metaphone::is_previous_char(&local, index, 'G')
                                    && !Metaphone::is_last_char(wdsz, index)
                                    && local.chars().nth(index + 1).map(|ch| FRONTV.contains(ch))
                                        == Some(true)
                                {
                                    code.push('J');
                                } else {
                                    code.push('K');
                                }
                            }
                        }
                        'H' => {
                            if Metaphone::is_last_char(wdsz, index)
                                || (index > 0
                                    && local.chars().nth(index - 1).map(|ch| VARSON.contains(ch))
                                        == Some(true))
                            {
                                // Doing nothing
                            } else if Metaphone::is_vowel(&local, index + 1) {
                                code.push('H');
                            }
                        }
                        'F' | 'J' | 'L' | 'M' | 'N' | 'R' => code.push(symb),
                        'K' if (index == 0 || !Metaphone::is_previous_char(&local, index, 'C')) => {
                            code.push(symb);
                        }
                        'P' => {
                            if Metaphone::is_next_char(&local, index, 'H') {
                                code.push('F');
                            } else {
                                code.push(symb);
                            }
                        }
                        'Q' => code.push('K'),
                        'S' => {
                            if Metaphone::region_match(&local, index, "SH")
                                || Metaphone::region_match(&local, index, "SIO")
                                || Metaphone::region_match(&local, index, "SIA")
                            {
                                code.push('X');
                            } else {
                                code.push('S');
                            }
                        }
                        'T' => {
                            if Metaphone::region_match(&local, index, "TIA")
                                || Metaphone::region_match(&local, index, "TIO")
                            {
                                code.push('X');
                            } else if Metaphone::region_match(&local, index, "TCH") {
                                // Doing nothing
                            } else if Metaphone::region_match(&local, index, "TH") {
                                code.push('0');
                            } else {
                                code.push('T');
                            }
                        }
                        'V' => code.push('F'),
                        'W' | 'Y'
                            if !Metaphone::is_last_char(wdsz, index)
                                && Metaphone::is_vowel(&local, index + 1) =>
                        {
                            code.push(symb);
                        }
                        'X' => {
                            code.push('K');
                            code.push('S');
                        }
                        'Z' => code.push('S'),
                        _ => {
                            // Doing nothing
                        }
                    }
                }

                // Don't truncate code if max length is ̀`None`
                if let Some(max_code_length) = self.max_code_length {
                    if code.len() > max_code_length {
                        code = code[..max_code_length].to_string();
                    }
                }
            } else {
                skip -= 1;
            }
        }

        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_metaphone_equal1() {
        let metaphone = Metaphone::default();
        let data: Vec<(&str, &str)> = vec![
            ("Case", "case"),
            ("CASE", "Case"),
            ("caSe", "cAsE"),
            ("quick", "cookie"),
        ];

        for (v1, v2) in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal2() {
        let metaphone = Metaphone::default();
        let data: Vec<(&str, &str)> = vec![("Lawrence", "Lorenza"), ("Gary", "Cahra")];

        for (v1, v2) in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_aero() {
        let metaphone = Metaphone::default();

        let v1 = "Aero";
        let data: Vec<&str> = vec!["Eure"];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_white() {
        let metaphone = Metaphone::default();

        let v1 = "White";
        let data: Vec<&str> = vec![
            "Wade", "Wait", "Waite", "Wat", "Whit", "Wiatt", "Wit", "Wittie", "Witty", "Wood",
            "Woodie", "Woody",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_albert() {
        let metaphone = Metaphone::default();

        let v1 = "Albert";
        let data: Vec<&str> = vec!["Ailbert", "Alberik", "Albert", "Alberto", "Albrecht"];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_gary() {
        let metaphone = Metaphone::default();

        let v1 = "Gary";
        let data: Vec<&str> = vec![
            "Cahra", "Cara", "Carey", "Cari", "Caria", "Carie", "Caro", "Carree", "Carri",
            "Carrie", "Carry", "Cary", "Cora", "Corey", "Cori", "Corie", "Correy", "Corri",
            "Corrie", "Corry", "Cory", "Gray", "Kara", "Kare", "Karee", "Kari", "Karia", "Karie",
            "Karrah", "Karrie", "Karry", "Kary", "Keri", "Kerri", "Kerrie", "Kerry", "Kira",
            "Kiri", "Kora", "Kore", "Kori", "Korie", "Korrie", "Korry",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_john() {
        let metaphone = Metaphone::default();

        let v1 = "John";
        let data: Vec<&str> = vec![
            "Gena", "Gene", "Genia", "Genna", "Genni", "Gennie", "Genny", "Giana", "Gianna",
            "Gina", "Ginni", "Ginnie", "Ginny", "Jaine", "Jan", "Jana", "Jane", "Janey", "Jania",
            "Janie", "Janna", "Jany", "Jayne", "Jean", "Jeana", "Jeane", "Jeanie", "Jeanna",
            "Jeanne", "Jeannie", "Jen", "Jena", "Jeni", "Jenn", "Jenna", "Jennee", "Jenni",
            "Jennie", "Jenny", "Jinny", "Jo Ann", "Jo-Ann", "Jo-Anne", "Joan", "Joana", "Joane",
            "Joanie", "Joann", "Joanna", "Joanne", "Joeann", "Johna", "Johnna", "Joni", "Jonie",
            "Juana", "June", "Junia", "Junie",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_knight() {
        let metaphone = Metaphone::default();

        let v1 = "Knight";
        let data: Vec<&str> = vec![
            "Hynda", "Nada", "Nadia", "Nady", "Nat", "Nata", "Natty", "Neda", "Nedda", "Nedi",
            "Netta", "Netti", "Nettie", "Netty", "Nita", "Nydia",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_mary() {
        let metaphone = Metaphone::default();

        let v1 = "Mary";
        let data: Vec<&str> = vec![
            "Mair", "Maire", "Mara", "Mareah", "Mari", "Maria", "Marie", "Mary", "Maura", "Maure",
            "Meara", "Merrie", "Merry", "Mira", "Moira", "Mora", "Moria", "Moyra", "Muire", "Myra",
            "Myrah",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_paris() {
        let metaphone = Metaphone::default();

        let v1 = "Paris";
        let data: Vec<&str> = vec!["Pearcy", "Perris", "Piercy", "Pierz", "Pryse"];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_peter() {
        let metaphone = Metaphone::default();

        let v1 = "Peter";
        let data: Vec<&str> = vec![
            "Peadar", "Peder", "Pedro", "Peter", "Petr", "Peyter", "Pieter", "Pietro", "Piotr",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_ray() {
        let metaphone = Metaphone::default();

        let v1 = "Ray";
        let data: Vec<&str> = vec!["Ray", "Rey", "Roi", "Roy", "Ruy"];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_susan() {
        let metaphone = Metaphone::default();

        let v1 = "Susan";
        let data: Vec<&str> = vec![
            "Siusan", "Sosanna", "Susan", "Susana", "Susann", "Susanna", "Susannah", "Susanne",
            "Suzann", "Suzanna", "Suzanne", "Zuzana",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_wright() {
        let metaphone = Metaphone::default();

        let v1 = "Wright";
        let data: Vec<&str> = vec!["Rota", "Rudd", "Ryde"];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_is_metaphone_equal_xalan() {
        let metaphone = Metaphone::default();

        let v1 = "Xalan";
        let data: Vec<&str> = vec![
            "Celene", "Celina", "Celine", "Selena", "Selene", "Selina", "Seline", "Suellen",
            "Xylina",
        ];
        for v2 in data.iter() {
            assert_eq!(
                metaphone.is_encoded_equals(v1, v2),
                Ok(true),
                "{v1} should be equals to {v2}"
            );
        }
    }

    #[test]
    fn test_metaphone() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("howl"), Ok("HL".to_string()));
        assert_eq!(metaphone.encode("testing"), Ok("TSTN".to_string()));
        assert_eq!(metaphone.encode("The"), Ok("0".to_string()));
        assert_eq!(metaphone.encode("quick"), Ok("KK".to_string()));
        assert_eq!(metaphone.encode("brown"), Ok("BRN".to_string()));
        assert_eq!(metaphone.encode("fox"), Ok("FKS".to_string()));
        assert_eq!(metaphone.encode("jumped"), Ok("JMPT".to_string()));
        assert_eq!(metaphone.encode("over"), Ok("OFR".to_string()));
        assert_eq!(metaphone.encode("the"), Ok("0".to_string()));
        assert_eq!(metaphone.encode("lazy"), Ok("LS".to_string()));
        assert_eq!(metaphone.encode("dogs"), Ok("TKS".to_string()));
    }

    #[test]
    fn test_word_ending_in_mb() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("COMB"), Ok("KM".to_string()));
        assert_eq!(metaphone.encode("TOMB"), Ok("TM".to_string()));
        assert_eq!(metaphone.encode("WOMB"), Ok("WM".to_string()));
    }

    #[test]
    fn test_discard_of_sce_or_sci_or_scy() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("SCIENCE"), Ok("SNS".to_string()));
        assert_eq!(metaphone.encode("SCENE"), Ok("SN".to_string()));
        assert_eq!(metaphone.encode("SCY"), Ok("S".to_string()));
    }

    #[test]
    fn test_region_match_is_anchored() {
        // region_match must match the test string AT the given index, not
        // anywhere in the remaining slice. An unanchored `contains` let a
        // later "SH" wrongly trigger the X sound on an earlier plain S.
        let metaphone = Metaphone::default();

        // The leading S is not followed by H, so it stays S; only the trailing
        // SH becomes X. commons-codec reference: "SX".
        assert_eq!(metaphone.encode("SASH"), Ok("SX".to_string()));
        assert_eq!(metaphone.encode("SASHA"), Ok("SX".to_string()));
    }

    #[test]
    fn test_why() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("WHY"), Ok("".to_string()));
    }

    #[test]
    fn test_words_with_cia() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("CIAPO"), Ok("XP".to_string()));
    }

    #[test]
    fn test_translate_of_sch_and_ch() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("SCHEDULE"), Ok("SKTL".to_string()));
        assert_eq!(metaphone.encode("SCHEMATIC"), Ok("SKMT".to_string()));
        assert_eq!(metaphone.encode("CHARACTER"), Ok("KRKT".to_string()));
        assert_eq!(metaphone.encode("TEACH"), Ok("TX".to_string()));
    }

    #[test]
    fn test_translate_of_ch_vowel_in_three_letter_word() {
        let metaphone = Metaphone::default();

        // Same as commons-codec: CH + vowel at the start is K from three letters on.
        assert_eq!(metaphone.encode("CHA"), "K");
        assert_eq!(metaphone.encode("CHI"), "K");
        assert_eq!(metaphone.encode("CHAT"), "KT");
        assert_eq!(metaphone.encode("CH"), "X");
    }

    #[test]
    fn test_translate_to_j_of_dge_or_dgi_or_dgy() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("DODGY"), Ok("TJ".to_string()));
        assert_eq!(metaphone.encode("DODGE"), Ok("TJ".to_string()));
        assert_eq!(metaphone.encode("ADGIEMTI"), Ok("AJMT".to_string()));
    }

    #[test]
    fn test_discard_of_silent_h_after_g() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("GHENT"), Ok("KNT".to_string()));
        assert_eq!(metaphone.encode("BAUGH"), Ok("B".to_string()));
    }

    #[test]
    fn test_discard_of_silent_gn() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("GNU"), Ok("N".to_string()));
        assert_eq!(metaphone.encode("SIGNED"), Ok("SNT".to_string()));
    }

    #[test]
    fn test_ph_to_f() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("PHISH"), Ok("FX".to_string()));
    }

    #[test]
    fn test_sh_and_sio_and_sia_to_x() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("SHOT"), Ok("XT".to_string()));
        assert_eq!(metaphone.encode("ODSIAN"), Ok("OTXN".to_string()));
        assert_eq!(metaphone.encode("PULSION"), Ok("PLXN".to_string()));
    }

    #[test]
    fn test_tio_and_tia_to_x() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("OTIA"), Ok("OX".to_string()));
        assert_eq!(metaphone.encode("PORTION"), Ok("PRXN".to_string()));
    }

    #[test]
    fn test_tch() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("RETCH"), Ok("RX".to_string()));
        assert_eq!(metaphone.encode("WATCH"), Ok("WX".to_string()));
    }

    #[test]
    fn test_exceed_length() {
        let metaphone = Metaphone::default();

        assert_eq!(metaphone.encode("AXEAXE"), Ok("AKSK".to_string()));
    }

    #[test]
    fn test_set_max_length_with_truncation() {
        let metaphone = Metaphone::new(Some(6));

        assert_eq!(metaphone.encode("AXEAXEAXE"), Ok("AKSKSK".to_string()));
    }

    #[test]
    fn test_unbounded_1() {
        let encoder = Metaphone::new(None);

        let result = encoder.encode("ALLERTON");
        assert_eq!(result, Ok("ALRTN".to_string()));
    }

    #[test]
    fn test_unbounded_2() {
        let encoder = Metaphone::new(None);

        let result = encoder.encode("synchronization");
        assert_eq!(result, Ok("SNXRNSXN".to_string()));
    }
}
