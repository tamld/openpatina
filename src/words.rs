//! From text to search words.

use std::cell::RefCell;

use tantivy::tokenizer::{
    AsciiFoldingFilter, Language, LowerCaser, RemoveLongFilter, SimpleTokenizer, Stemmer, TextAnalyzer, TokenStream,
};

/// Words that carry no meaning in a question, in English and Vietnamese.
const WORDS: &str = " a about an and any are as at be by can could did do does for from get had has have how i if in \
is it its let may me my no not of on or our shall should so some such than that the their them then there these they \
this to use was we were what when where which who why will with would you your \
bị bởi các cái cho chưa có của cũng cùng còn do đã đang đây để đến đó được em anh gì hay hoặc hơn khi là làm lại lên mà mình mỗi \
một nào này nên nếu những như nhưng ở phải ra rằng rồi sẽ sao tại thì theo trên trong từ và vào vẫn về vì với \
";

fn is_stopword(word: &str) -> bool {
    let w = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    w.is_empty() || WORDS.contains(&format!(" {w} "))
}

/// Lower case, no accents (so Vietnamese matches with and without marks), English stems.
pub fn analyzer() -> TextAnalyzer {
    TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(60))
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .filter(Stemmer::new(Language::English))
        .build()
}

/// Call `f` for each normalized word of a text.
pub fn analyze(text: &str, mut f: impl FnMut(&str)) {
    thread_local!(static ANALYZER: RefCell<TextAnalyzer> = RefCell::new(analyzer()));
    ANALYZER.with_borrow_mut(|a| a.token_stream(text).process(&mut |t| f(&t.text)));
}

/// The distinct words of a question that are worth searching for.
pub fn terms(words: &str) -> Vec<String> {
    let kept: Vec<&str> = words.split_whitespace().filter(|w| !is_stopword(w)).collect();
    let mut out: Vec<String> = Vec::new();
    analyze(&kept.join(" "), |t| {
        if out.len() < 24 && !out.iter().any(|o| o == t) {
            out.push(t.to_owned());
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::{is_stopword, terms};

    #[test]
    fn drops_filler_in_both_languages_and_keeps_meaning() {
        assert!(is_stopword("The") && is_stopword("được") && is_stopword("what?") && is_stopword("--"));
        assert!(!is_stopword("9router") && !is_stopword("dung") && !is_stopword("model"));
    }

    #[test]
    fn terms_are_folded_stemmed_and_unique() {
        assert_eq!(terms("Cấu hình bảo mật"), ["cau", "hinh", "bao", "mat"]);
        assert_eq!(terms("Routers router, the ROUTER"), ["router"]);
        assert!(terms("what is the").is_empty());
    }
}
