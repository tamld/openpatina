//! Words that carry no meaning in a question, in English and Vietnamese (without accents).

const WORDS: &str = " a about an and any are as at be by can could did do does for from get had has have how i if in \
is it its let may me my no not of on or our shall should so some such than that the their them then there these they \
this to use was we were what when where which who why will with would you your \
";

pub fn is_stopword(word: &str) -> bool {
    let w = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    w.is_empty() || WORDS.contains(&format!(" {w} "))
}
