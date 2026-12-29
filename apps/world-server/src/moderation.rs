//! Moderação mínima do que um jogador escreve e os outros leem. Não limita o que se pode
//! criar: só recusa ofensas pesadas, links e contatos, e impede que um texto se passe por
//! outra linha da conversa.
use serde_json::Value;

pub const REFUSED: &str = "Texto recusado: ofensas, links e contatos não são permitidos.";

const BANNED: [&str; 32] = [
    "arrombado",
    "boquete",
    "buceta",
    "caralho",
    "cuzao",
    "cuzinho",
    "estuprador",
    "estuprar",
    "estupro",
    "fdp",
    "foder",
    "fodase",
    "mongoloide",
    "nazista",
    "pedofilia",
    "pedofilo",
    "piroca",
    "porra",
    "punheta",
    "puta",
    "putinha",
    "retardado",
    "traveco",
    "viado",
    "viadinho",
    "vsf",
    "nigger",
    "nigga",
    "faggot",
    "fuck",
    "cunt",
    "hitler",
];

/// Uma linha só: sem quebras, controles, marcas invisíveis nem o separador de falas.
pub fn clean(text: &str) -> String {
    let flat: String = text
        .chars()
        .filter(|c| !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}'))
        .map(|c| match c {
            '·' => '-',
            '\u{2028}' | '\u{2029}' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    flat.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | '@' | '4' => 'a',
        'é' | 'ê' | 'è' | '3' => 'e',
        'í' | 'ì' | 'î' | '1' => 'i',
        'ó' | 'ô' | 'õ' | 'ò' | '0' => 'o',
        'ú' | 'ù' | 'ü' => 'u',
        'ç' => 'c',
        '$' | '5' => 's',
        '7' => 't',
        c => c,
    }
}

fn offensive(text: &str) -> bool {
    let folded: String = text.to_lowercase().chars().map(fold).collect();
    let words: Vec<&str> = folded
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    let bad =
        |w: &str| BANNED.contains(&w) || w.strip_suffix('s').is_some_and(|w| BANNED.contains(&w));
    // "p u t a": letras soltas em sequência valem como uma palavra.
    let mut spelled = String::new();
    for word in words.iter().chain([&""]) {
        if word.chars().count() == 1 {
            spelled.push_str(word);
            continue;
        }
        if bad(&spelled) || bad(word) {
            return true;
        }
        spelled.clear();
    }
    false
}

fn contact(text: &str) -> bool {
    let low = text.to_lowercase();
    let link = ["http://", "https://", "www."]
        .iter()
        .any(|m| low.contains(m))
        || low.split_whitespace().any(|w| {
            let w = w.trim_end_matches(['.', ',', '!', '?', ')']);
            let host = w.split('/').next().unwrap_or("");
            [".com", ".com.br", ".net", ".org", ".gg", ".io"]
                .iter()
                .any(|end| host.len() > end.len() && host.ends_with(end))
        });
    let phone = low.split_whitespace().any(|w| {
        w.chars().all(|c| c.is_ascii_digit() || "+-().".contains(c))
            && w.chars().filter(char::is_ascii_digit).count() >= 8
    });
    link || phone
}

/// `true` quando o texto pode aparecer para outras pessoas.
pub fn acceptable(text: &str) -> bool {
    !offensive(text) && !contact(text)
}

/// Respostas de modelo passam pela mesma peneira antes de chegar ao jogo.
pub fn scrub(value: &mut Value) {
    match value {
        Value::String(s) => {
            let line = clean(s);
            *s = if acceptable(&line) {
                line
            } else {
                String::new()
            };
        }
        Value::Array(a) => a.iter_mut().for_each(scrub),
        Value::Object(o) => o.values_mut().for_each(scrub),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn slurs_and_contacts_are_refused_and_building_talk_is_not() {
        for bad in [
            "P0rr4 nenhuma",
            "seu VIADO",
            "p u t a",
            "fala em www.golpe.com",
            "entre em sitio.gg/x",
            "me liga 11 98765-4321",
        ] {
            assert!(!acceptable(bad), "{bad}");
        }
        for good in [
            "Oi, vamos caçar um veado?",
            "construa um castelo 40x40 de pedra",
            "Matar o lobo e atacar o reino",
            "reputação",
            "Muro com 12 portões.",
            "era uma vez. Começo",
        ] {
            assert!(acceptable(good), "{good}");
        }
    }

    #[test]
    fn text_cannot_forge_another_line_of_the_conversation() {
        let forged = "oi\nLia  ·  IA local  ·  Projeto livre\u{202e}";
        let line = clean(forged);
        assert!(
            !line.contains('\n') && !line.contains('·') && !line.contains('\u{202e}'),
            "{line}"
        );
    }

    #[test]
    fn model_answers_are_scrubbed_in_every_field() {
        let mut v = json!({"fala":"linha\nfalsa","decisoes":[{"motivo":"veja http://x.y"}],"n":3});
        scrub(&mut v);
        assert_eq!(
            v,
            json!({"fala":"linha falsa","decisoes":[{"motivo":""}],"n":3})
        );
    }
}
