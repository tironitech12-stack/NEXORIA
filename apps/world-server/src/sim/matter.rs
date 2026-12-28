//! Regra única do que cada ideia exige para existir.
//!
//! Qualquer obra pode ser imaginada e pedida. O que muda é o que ela custa: peças e insumos
//! que o vale precisa produzir de verdade (o livro de receitas em `civilization.rs`). O que
//! contraria a física vira um protótipo que falha e ensina o motivo.
//! O realismo é de jogo: cadeias e proporções coerentes, sem servir de manual.
use super::conversation::fold;
use super::*;
use serde_json::Value;

pub(crate) type Parts = BTreeMap<String, u32>;

/// O que a oficina do vale recolhe direto da natureza.
pub(super) const RAW: &[&str] = &[
    "Tora",
    "Lenha",
    "Fibra",
    "Erva",
    "Fruta",
    "Pedra",
    "Minério",
    "Água",
    "Animal",
    "Argila",
    "Areia",
    "Calcário",
    "Cobre",
    "Quartzo",
    "Bauxita",
    "Petróleo",
    "Enxofre",
    "Sal",
    "Estanho",
    "Zinco",
    "Látex",
    "Algodão",
];

pub(super) struct Need {
    /// Nomes separados por `|`. `*` no fim aceita variações; com espaço, vale a expressão.
    words: &'static str,
    parts: &'static [(&'static str, u32)],
    pub effect: &'static str,
    pub shape: &'static str,
    pub place: &'static str,
}
const fn need(
    words: &'static str,
    parts: &'static [(&'static str, u32)],
    effect: &'static str,
    shape: &'static str,
    place: &'static str,
) -> Need {
    Need {
        words,
        parts,
        effect,
        shape,
        place,
    }
}

/// Obras do catálogo que não saem só de madeira e pedra. Nome exato; substitui o custo antigo.
const WORKS: &[Need] = &[
    need("foguete", &[("Foguete", 1)], "transporte", "tower", "terra"),
    need(
        "base lunar",
        &[("Base lunar", 1)],
        "abrigo",
        "blocks",
        "terra",
    ),
    need(
        "plataforma",
        &[("Plataforma", 1)],
        "transporte",
        "blocks",
        "terra",
    ),
    need("caldeira", &[("Caldeira", 1)], "oficina", "blocks", "terra"),
    need("motor", &[("Motor", 1)], "oficina", "blocks", "terra"),
    need("gerador", &[("Gerador", 1)], "oficina", "blocks", "terra"),
    need("fabrica", &[("Fábrica", 1)], "oficina", "blocks", "terra"),
    need("hospital", &[("Hospital", 1)], "cuidado", "blocks", "terra"),
    need(
        "laboratorio|laboratorio publico|laboratorio clinico",
        &[("Laboratório", 1)],
        "ensino",
        "blocks",
        "terra",
    ),
    need(
        "oficina eletrica",
        &[("Tijolo", 6), ("Fio", 6), ("Energia", 2)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "antena|antena de radio|casa de radio|estudio",
        &[("Rádio", 1), ("Aço", 2), ("Fio", 3), ("Energia", 1)],
        "sinal",
        "tower",
        "terra",
    ),
    need(
        "elevador|elevador de obra",
        &[
            ("Motor elétrico", 1),
            ("Aço", 3),
            ("Engrenagem", 2),
            ("Energia", 1),
        ],
        "caminho",
        "tower",
        "terra",
    ),
    need(
        "guindaste|guindaste portuario|grua",
        &[
            ("Motor elétrico", 1),
            ("Aço", 5),
            ("Engrenagem", 3),
            ("Energia", 1),
        ],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "betoneira",
        &[
            ("Motor elétrico", 1),
            ("Aço", 2),
            ("Engrenagem", 2),
            ("Energia", 1),
        ],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "andaime metalico",
        &[("Aço", 3)],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "trilho|patio ferroviario|girador|passagem de nivel",
        &[("Aço", 4), ("Tábua", 6), ("Pedra", 4)],
        "caminho",
        "blocks",
        "terra",
    ),
    need(
        "oficina ferroviaria|oficina mecanica|funilaria|serralheria",
        &[("Aço", 3), ("Engrenagem", 2), ("Tijolo", 6)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "ponte ferroviaria|ponte ferroviaria de pedra",
        &[("Aço", 6), ("Concreto", 4)],
        "travessia",
        "blocks",
        "rio",
    ),
    need(
        "viaduto|viaduto ferroviario|tunel ferroviario|tunel de pedestres",
        &[("Aço", 4), ("Concreto", 6)],
        "caminho",
        "blocks",
        "terra",
    ),
    need(
        "barragem",
        &[("Concreto", 10), ("Aço", 2)],
        "agua",
        "blocks",
        "margem",
    ),
    need(
        "estacao de tratamento",
        &[("Concreto", 4), ("Areia", 4), ("Carvão", 2)],
        "agua",
        "blocks",
        "terra",
    ),
    need(
        "bomba d'agua|casa de bombas|poco artesiano",
        &[("Engrenagem", 1), ("Aço", 2), ("Tábua", 2)],
        "agua",
        "blocks",
        "terra",
    ),
    need(
        "painel",
        &[("Painel solar", 2)],
        "oficina",
        "blocks",
        "terra",
    ),
    need("bateria", &[("Bateria", 4)], "oficina", "blocks", "terra"),
    need(
        "poste de energia",
        &[("Fio", 3), ("Tora", 1)],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "subestacao",
        &[("Fio", 6), ("Aço", 3), ("Concreto", 2)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "usina|casa de forca|casa de forca provisoria",
        &[("Caldeira", 1), ("Gerador", 1), ("Fio", 4), ("Tijolo", 8)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "casa de maquinas",
        &[("Motor", 1), ("Tijolo", 4)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "refinaria",
        &[("Aço", 6), ("Tijolo", 4), ("Engrenagem", 1), ("Energia", 2)],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "siderurgica",
        &[("Tijolo", 12), ("Ferro", 6), ("Carvão", 6), ("Motor", 1)],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "aerodromo|pista de pouso|heliponto",
        &[("Concreto", 8)],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "torre de controle",
        &[("Rádio", 1), ("Concreto", 4), ("Aço", 3), ("Vidro", 3)],
        "vigia",
        "tower",
        "terra",
    ),
    need(
        "posto",
        &[("Combustível", 4), ("Concreto", 2), ("Aço", 1)],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "borracharia",
        &[("Borracha", 3), ("Tijolo", 4)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "cinema",
        &[
            ("Lente", 1),
            ("Motor elétrico", 1),
            ("Tijolo", 6),
            ("Energia", 1),
        ],
        "encontro",
        "blocks",
        "terra",
    ),
    need(
        "telegrafo",
        &[("Fio", 5), ("Bateria", 1), ("Aço", 1), ("Tora", 2)],
        "sinal",
        "tower",
        "terra",
    ),
    need(
        "central telefonica",
        &[("Fio", 8), ("Circuito", 2), ("Tijolo", 4), ("Energia", 1)],
        "sinal",
        "blocks",
        "terra",
    ),
    need(
        "grafica|editora|jornal",
        &[("Engrenagem", 2), ("Ferro", 2), ("Papel", 4), ("Tábua", 4)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "relogio",
        &[("Engrenagem", 2), ("Tábua", 2)],
        "sinal",
        "tower",
        "terra",
    ),
    need(
        "semaforo",
        &[
            ("Fio", 1),
            ("Circuito", 1),
            ("Vidro", 1),
            ("Aço", 1),
            ("Energia", 1),
        ],
        "sinal",
        "tower",
        "terra",
    ),
    need(
        "planetario|telescopio",
        &[("Lente", 2), ("Tábua", 4), ("Metal", 1)],
        "ensino",
        "tower",
        "terra",
    ),
    need(
        "janela|estufa|casa de vegetacao|forno solar",
        &[("Vidro", 4), ("Tábua", 4)],
        "comida",
        "blocks",
        "terra",
    ),
];

/// Invenções fora do catálogo. Cada coisa citada no nome soma o que ela exige.
const IDEAS: &[Need] = &[
    need(
        "foguete*|espaconave|nave espacial|onibus espacial",
        &[("Foguete", 1)],
        "transporte",
        "tower",
        "terra",
    ),
    need(
        "satelite*|sonda espacial|telescopio espacial",
        &[
            ("Foguete", 1),
            ("Painel solar", 2),
            ("Rádio", 1),
            ("Circuito", 2),
            ("Liga", 1),
        ],
        "sinal",
        "tower",
        "terra",
    ),
    need(
        "estacao espacial|colonia lunar|base espacial|colonia em marte",
        &[
            ("Em órbita", 2),
            ("Painel solar", 4),
            ("Liga", 4),
            ("Oxigênio líquido", 2),
        ],
        "abrigo",
        "tower",
        "terra",
    ),
    need(
        "plataforma de lancamento",
        &[("Plataforma", 1)],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "aviao*|avioes|aeronave*|biplano*|hidroaviao|helicoptero*",
        &[
            ("Alumínio", 5),
            ("Motor a combustão", 1),
            ("Combustível", 2),
            ("Borracha", 1),
            ("Vidro", 1),
        ],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "jato|jatinho",
        &[
            ("Liga", 5),
            ("Aço", 3),
            ("Combustível", 4),
            ("Navegação", 1),
            ("Vidro", 1),
        ],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "drone*",
        &[
            ("Alumínio", 1),
            ("Motor elétrico", 2),
            ("Bateria", 1),
            ("Circuito", 2),
            ("Sensor", 1),
        ],
        "vigia",
        "blocks",
        "terra",
    ),
    need(
        "planador*|asa delta|paraquedas",
        &[("Tecido", 4), ("Tábua", 3), ("Fibra", 3)],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "dirigivel|zepelim",
        &[
            ("Tecido", 10),
            ("Hidrogênio líquido", 4),
            ("Alumínio", 3),
            ("Motor a combustão", 1),
            ("Combustível", 1),
        ],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "balao",
        &[("Tecido", 8), ("Fibra", 4), ("Carvão", 2)],
        "transporte",
        "tower",
        "terra",
    ),
    need(
        "carro|carros|automovel|automoveis|caminhao|caminhoes|onibus|van|trator|moto|motocicleta",
        &[
            ("Aço", 4),
            ("Motor a combustão", 1),
            ("Borracha", 2),
            ("Combustível", 1),
            ("Vidro", 1),
        ],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "carro eletrico|onibus eletrico|moto eletrica",
        &[("Motor elétrico", 1), ("Bateria", 4), ("Circuito", 1)],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "bicicleta*|triciclo",
        &[("Aço", 1), ("Engrenagem", 1), ("Borracha", 1)],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "trem|trens|locomotiva*|metro|bonde",
        &[
            ("Aço", 6),
            ("Caldeira", 1),
            ("Motor", 1),
            ("Carvão", 3),
            ("Tábua", 4),
        ],
        "transporte",
        "blocks",
        "terra",
    ),
    need(
        "teleferico",
        &[("Motor elétrico", 1), ("Aço", 5), ("Energia", 1)],
        "caminho",
        "tower",
        "terra",
    ),
    need(
        "submarino*",
        &[
            ("Aço", 8),
            ("Motor elétrico", 1),
            ("Bateria", 4),
            ("Vidro", 1),
            ("Borracha", 1),
        ],
        "barco",
        "blocks",
        "margem",
    ),
    need(
        "lancha*|barco a motor|navio a vapor|jet ski",
        &[
            ("Aço", 3),
            ("Motor a combustão", 1),
            ("Combustível", 1),
            ("Tábua", 6),
        ],
        "barco",
        "blocks",
        "margem",
    ),
    need(
        "robo|robos|androide*|automato*|ciborgue",
        &[
            ("Liga", 1),
            ("Motor elétrico", 2),
            ("Circuito", 3),
            ("Sensor", 2),
            ("Bateria", 1),
        ],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "computador*|notebook|servidor de dados|datacenter|data center|internet|supercomputador|inteligencia artificial",
        &[
            ("Computador", 1),
            ("Circuito", 4),
            ("Fio", 4),
            ("Energia", 3),
        ],
        "ensino",
        "blocks",
        "terra",
    ),
    need(
        "celular*|smartphone*|telefone*",
        &[("Circuito", 2), ("Rádio", 1), ("Bateria", 1), ("Vidro", 1)],
        "sinal",
        "blocks",
        "terra",
    ),
    need(
        "televisao|televisor|tv",
        &[("Circuito", 2), ("Vidro", 2), ("Rádio", 1), ("Energia", 1)],
        "sinal",
        "blocks",
        "terra",
    ),
    need(
        "radio|radar|sonar",
        &[("Rádio", 1), ("Aço", 1), ("Energia", 1)],
        "sinal",
        "tower",
        "terra",
    ),
    need(
        "laser*",
        &[
            ("Circuito", 2),
            ("Lente", 2),
            ("Quartzo", 1),
            ("Energia", 4),
        ],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "nuclear|reator*|atomic*",
        &[
            ("Urânio", 4),
            ("Concreto", 12),
            ("Aço", 8),
            ("Caldeira", 1),
            ("Gerador", 1),
            ("Sensor", 4),
        ],
        "oficina",
        "blocks",
        "margem",
    ),
    need(
        "hidreletrica*|hidroeletrica*",
        &[("Concreto", 10), ("Aço", 3), ("Gerador", 1), ("Fio", 4)],
        "oficina",
        "blocks",
        "margem",
    ),
    need(
        "eolic*|aerogerador*|turbina*",
        &[("Aço", 4), ("Gerador", 1), ("Engrenagem", 2), ("Fio", 3)],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "usina solar|energia solar|placa solar|painel solar|paineis solares|fazenda solar",
        &[("Painel solar", 4), ("Fio", 2), ("Bateria", 1)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "termeletrica*|usina a vapor|maquina a vapor",
        &[("Caldeira", 1), ("Motor", 1), ("Carvão", 3), ("Tijolo", 4)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "geladeira*|refrigerador*|freezer|ar condicionado|camara fria",
        &[
            ("Motor elétrico", 1),
            ("Cobre", 2),
            ("Aço", 2),
            ("Energia", 1),
        ],
        "estoque",
        "blocks",
        "terra",
    ),
    need(
        "lampada*|luz eletrica|poste eletrico|holofote*|letreiro",
        &[("Vidro", 1), ("Fio", 2), ("Energia", 1)],
        "luz",
        "tower",
        "terra",
    ),
    need(
        "eletric*|eletronic*",
        &[("Fio", 3), ("Energia", 2)],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "raio x|tomografo|ressonancia|ultrassom",
        &[("Circuito", 3), ("Fio", 3), ("Vidro", 2), ("Energia", 3)],
        "cuidado",
        "blocks",
        "terra",
    ),
    need(
        "vacina*|antibiotico*|remedio*",
        &[("Medicamento", 3), ("Vidro", 1)],
        "cuidado",
        "blocks",
        "terra",
    ),
    need(
        "predio*|edificio*|arranha ceu|arranha-ceu|shopping|torre de vidro",
        &[
            ("Concreto", 8),
            ("Aço", 5),
            ("Vidro", 4),
            ("Fio", 2),
            ("Energia", 2),
        ],
        "abrigo",
        "tower",
        "terra",
    ),
    need(
        "impressora*|torno cnc|maquina de costura|escada rolante|esteira",
        &[
            ("Motor elétrico", 1),
            ("Aço", 2),
            ("Engrenagem", 2),
            ("Energia", 1),
        ],
        "oficina",
        "blocks",
        "terra",
    ),
    need(
        "telescopio*|microscopio*|binoculo*|camera*|projetor",
        &[("Lente", 2), ("Tábua", 2), ("Metal", 1)],
        "ensino",
        "tower",
        "terra",
    ),
    need(
        "refinaria*|petroquimica",
        &[("Aço", 6), ("Tijolo", 4), ("Energia", 2)],
        "oficina",
        "tower",
        "terra",
    ),
    need(
        "asfalto|rodovia|aeroporto*",
        &[("Concreto", 10), ("Petróleo", 2)],
        "transporte",
        "blocks",
        "terra",
    ),
];

/// Representações e lugares que falam de algo sem ser aquilo: "Museu do foguete".
const ABOUT: &[&str] = &[
    "maquete",
    "miniatura",
    "brinquedo",
    "estatua",
    "escultura",
    "desenho",
    "quadro",
    "pintura",
    "monumento",
    "memorial",
    "museu",
    "escola",
    "clube",
    "loja",
    "praca",
    "jardim",
    "parque",
    "livro",
    "festa",
    "poema",
    "teatro",
    "placa",
];

const LAWS: &[(&str, &str)] = &[
    (
        "moto perpetuo|motor perpetuo|movimento perpetuo|energia infinita|energia gratis|energia do nada",
        "Parou sozinho. Nenhuma máquina devolve mais energia do que recebe, e o atrito sempre leva uma parte.",
    ),
    (
        "maquina do tempo|viagem no tempo|viajar no tempo|voltar no tempo",
        "Nada aconteceu. O tempo só anda para a frente, e nenhum arranjo de peças muda isso.",
    ),
    (
        "teletransport*",
        "Nada saiu do lugar. A matéria precisa percorrer o caminho para chegar do outro lado.",
    ),
    (
        "antigravidade|anti gravidade|antigravitacional",
        "Caiu. A gravidade não se desliga: para subir é preciso empurrar ar ou jogar massa para baixo.",
    ),
    (
        "mais rapido que a luz|velocidade da luz|dobra espacial|hiperespaco",
        "Não acelera assim. Quanto mais rápido, mais energia custa, e nada com massa alcança a luz.",
    ),
    (
        "pedra filosofal|chumbo em ouro|ferro em ouro|transmutacao|alquimia",
        "Continua sendo o mesmo metal. Fogo e mistura rearranjam os átomos, mas não trocam um elemento por outro.",
    ),
    (
        "elixir da vida|imortalidade|ressuscita*|reviver os mortos",
        "Não funcionou. O corpo que para não volta: a morte é definitiva.",
    ),
    (
        "materia do nada|criar materia|multiplicar ouro|multiplicador de ouro",
        "A balança deu o mesmo peso. Matéria não surge do nada: o que sai é o que entrou.",
    ),
];

/// Só existe nas histórias. Na dúvida a ideia passa: a lista traz apenas o que é claramente magia.
const MAGIC: &str = "varinha magica|varinha de condao|feitico*|magia|portal magico|portal dimensional|portal interdimensional|portal para outro mundo|portal para outra dimensao|tapete voador|tapete magico|vassoura voadora|pocao magica|pocao do amor|pocao de invisibilidade|capa de invisibilidade|capa da invisibilidade|anel magico|cajado magico|espada magica|espelho magico|lampada do genio|cristal magico|po de fada|escama de dragao|chifre de unicornio|pena de fenix|mana";

/// Criaturas que ninguém constrói quando são a própria coisa pedida ("um dragão").
const CREATURES: &[&str] = &[
    "dragao", "dragoes", "unicornio", "fenix", "fada", "duende", "elfo", "ogro", "troll", "zumbi",
    "vampiro", "lobisomem", "sereia", "centauro", "minotauro", "pegaso", "quimera", "basilisco",
    "gnomo", "demonio",
];

/// Lugares de verdade que podem homenagear qualquer coisa: "Casa da imortalidade".
const PLACED: &[&str] = &[
    "casa", "torre", "castelo", "templo", "salao", "biblioteca", "muro", "muralha", "altar",
    "santuario", "fonte", "arco", "portao", "observatorio", "cabana",
];

const TALE: &str = "Nada ganhou vida. Isso só existe nas histórias: dá para fazer a figura ou o enfeite, não a magia.";

fn fantasy(name: &str) -> bool {
    let tokens: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .skip_while(|w| matches!(*w, "um" | "uma" | "o" | "a" | "meu" | "minha" | "criar" | "invocar"))
        .collect();
    if tokens.iter().any(|w| matches!(*w, "brinquedo" | "enfeite" | "decoracao")) {
        return false;
    }
    if cites(name, MAGIC) {
        return true;
    }
    // "Dragão de madeira" e "dragão de Komodo" existem; "dragão" e "dragão de fogo", não.
    tokens.first().is_some_and(|w| CREATURES.contains(w))
        && !tokens.windows(2).any(|p| {
            matches!(p[0], "de" | "do" | "da" | "em") && !matches!(p[1], "fogo" | "verdade" | "carne")
        })
}

/// Por que a ideia não funciona. Vazio quando é coisa do mundo real.
fn refutation(name: &str, detail: &str) -> &'static str {
    let mut words = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let placed = words.next().is_some_and(|w| PLACED.contains(&w));
    if placed && matches!(words.next(), Some("da" | "do" | "das" | "dos")) {
        return "";
    }
    // O que um lugar guarda ou celebra não o torna impossível.
    let all = if placed { name.to_string() } else { format!("{name} {detail}") };
    if let Some((_, why)) = LAWS.iter().find(|(words, _)| cites(&all, words)) {
        why
    } else if fantasy(name) {
        TALE
    } else {
        ""
    }
}

fn cites(text: &str, words: &str) -> bool {
    let clean: String = text
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let tokens: Vec<&str> = clean.split_whitespace().collect();
    words.split('|').any(|word| {
        let (word, open) = word.strip_suffix('*').map_or((word, false), |w| (w, true));
        let asked: Vec<String> = word
            .split(|c: char| !c.is_alphanumeric())
            .map(str::to_string)
            .collect();
        tokens.windows(asked.len()).any(|seen| {
            seen.iter().zip(&asked).enumerate().all(|(k, (s, w))| {
                *s == w || (open && k + 1 == asked.len() && s.starts_with(w.as_str()))
            })
        })
    })
}

#[derive(Default)]
pub(super) struct Verdict {
    pub parts: Parts,
    pub effect: &'static str,
    pub shape: &'static str,
    pub place: &'static str,
    /// Por que não funciona, quando a ideia contraria a física.
    pub law: &'static str,
}

/// Nome que o catálogo dá ao que ele não conhece.
const FREE: &str = "Obra livre";

/// O que a realidade cobra por esta ideia. Vazio: madeira, pedra e trabalho bastam.
pub(super) fn judge(name: &str, detail: &str, catalogued: bool) -> Verdict {
    let said = fold(name);
    // "Um foguete" e "nave espacial" custam o mesmo que "Foguete".
    let plain = ["uma ", "um "]
        .iter()
        .find_map(|a| said.trim().strip_prefix(a))
        .unwrap_or(said.trim());
    let cost = |key: &str| {
        WORKS
            .iter()
            .find(|n| n.words.split('|').any(|w| w == key))
    };
    let work = catalog::infer(name, "");
    // O nome próprio de uma obra vence o apelido de outra: "Pista" não é um aeródromo.
    let named = || catalog::WORKS.iter().any(|w| fold(w.name) == plain);
    let key = if work.name == FREE || cost(plain).is_some() || named() {
        plain.to_string()
    } else {
        fold(work.name)
    };
    let mut out = Verdict::default();
    let first = key
        .split(|c: char| !c.is_alphanumeric())
        .find(|w| !w.is_empty() && !matches!(*w, "um" | "uma" | "o" | "a"))
        .unwrap_or("");
    let ideas: Vec<&Need> = if let Some(exact) = cost(&key) {
        vec![exact]
    } else if catalogued || ABOUT.contains(&first) {
        return out;
    } else {
        out.law = refutation(&key, &fold(detail));
        if !out.law.is_empty() {
            return out;
        }
        IDEAS.iter().filter(|n| cites(&key, n.words)).collect()
    };
    if let Some(n) = ideas.first() {
        (out.effect, out.shape, out.place) = (n.effect, n.shape, n.place);
    }
    for &(item, n) in ideas.iter().flat_map(|n| n.parts) {
        let v = out.parts.entry(item.into()).or_default();
        *v = (*v).max(n);
    }
    out
}

/// Peças de cada obra do catálogo, na ordem dele. Calculado uma vez: a escolha consulta sempre.
pub(super) fn catalogued(i: usize) -> &'static Parts {
    static COSTS: std::sync::OnceLock<Vec<Parts>> = std::sync::OnceLock::new();
    &COSTS.get_or_init(|| {
        catalog::WORKS
            .iter()
            .map(|w| judge(w.name, "", true).parts)
            .collect()
    })[i]
}

/// Nome como o vale escreve. Sem correspondência, devolve o que a pessoa disse.
pub(super) fn known(item: &str) -> String {
    // "engrenagens" e "motores" valem como "Engrenagem" e "Motor".
    let stem = |s: &str| {
        let s = fold(s.trim());
        let s = s.trim_end_matches('s').trim_end_matches('e');
        s.strip_suffix('n').map_or(s.into(), |v| format!("{v}m"))
    };
    let key: String = stem(item);
    RAW.iter()
        .copied()
        .chain(civilization::makes())
        .chain(discovery::results())
        .find(|k| stem(k) == key)
        .map_or_else(|| item.trim().chars().take(28).collect(), |k| k.to_string())
}

/// O que a IA pode pedir numa invenção.
pub(crate) fn names() -> Vec<&'static str> {
    RAW.iter().copied().chain(civilization::makes()).collect()
}

/// Se a vila sabe produzir ou recolher. O resto depende de quem descobrir e entregar.
/// A peça em si desafia a física.
pub(super) fn impossible(item: &str) -> bool {
    let said = fold(item);
    LAWS.iter().any(|(words, _)| cites(&said, words)) || fantasy(&said)
}

pub(super) fn village_makes(item: &str) -> bool {
    RAW.contains(&item) || civilization::makes().any(|k| k == item)
}

/// Materiais propostos pela IA: `{"Aço":2}` ou `["Aço"]`.
pub(super) fn proposed(materials: &Value) -> Parts {
    let mut out = Parts::new();
    let mut add = |k: &str, n: u64| {
        if k.chars().any(char::is_alphabetic) && out.len() < 12 {
            let v = out.entry(known(k)).or_default();
            *v = (*v).max(n.clamp(1, 20) as u32);
        }
    };
    match materials {
        Value::Object(map) => map
            .iter()
            .for_each(|(k, v)| add(k, v.as_f64().unwrap_or(1.) as u64)),
        Value::Array(list) => list
            .iter()
            .filter_map(Value::as_str)
            .for_each(|k| add(k, 1)),
        _ => (),
    }
    out
}

pub(super) fn list(parts: &Parts) -> String {
    parts
        .iter()
        .map(|(k, n)| format!("{n} {k}"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl Land {
    /// Entrega às obras à espera o que já foi produzido e devolve o que sobrou de quem morreu.
    pub(super) fn deliver_parts(&mut self) {
        let t = self.tick;
        let pop = self
            .people
            .iter()
            .filter(|a| a.hp > 0 && a.home.is_some())
            .count() as u32;
        for i in 0..self.people.len() {
            let a = &mut self.people[i];
            if a.hp <= 0 {
                for d in a.business.waiting.drain(..) {
                    for (k, n) in d.held {
                        self.village.put(&k, n);
                    }
                }
                continue;
            }
            // Obra começada antes desta regra: a ideia continua, agora com o custo real.
            if let Some(old) = a
                .business
                .idea
                .take_if(|d| d.parts.is_empty() && !judge(&d.name, "", true).parts.is_empty())
            {
                a.propose_creation(&old.name, &old.description);
            }
            for d in &mut a.business.waiting {
                // Projetos antigos parados por uma peça que ninguém sabe fazer.
                d.improvise();
                for (k, &n) in &d.parts {
                    let have = d.held.get(k).copied().unwrap_or(0);
                    if have >= n {
                        continue;
                    }
                    let own = a.goods.get(k).copied().unwrap_or(0).min(n - have);
                    if own > 0 {
                        *a.goods.get_mut(k).unwrap() -= own;
                    }
                    // O estoque do vale é de quem mora nele. Comida, remédio e energia do dia ficam.
                    let spare = if a.home.is_some() {
                        self.village
                            .qty(k)
                            .saturating_sub(civilization::reserve(k).max(civilization::daily(k, pop)))
                            .min(n - have - own)
                    } else {
                        0
                    };
                    if spare > 0 {
                        self.village.take(k, spare);
                    }
                    if own + spare > 0 {
                        *d.held.entry(k.clone()).or_default() += own + spare;
                    }
                }
            }
            if a.business.idea.is_none()
                && let Some(k) = a.business.waiting.iter().position(Design::supplied)
            {
                let d = a.business.waiting.remove(k);
                a.note(
                    t,
                    &format!("As peças de {} estão prontas. Vou montar.", d.name),
                );
                a.business.idea = Some(d);
                a.business.wish = None;
            }
        }
    }
    /// Próxima peça que a oficina deve fazer para um projeto pessoal, com o nome do projeto.
    /// Reveza entre as peças pedidas: uma sem fonte no mapa não trava os outros projetos.
    pub(super) fn commission(&self) -> Option<(String, String)> {
        let mut asked: Vec<(usize, String, String)> = self
            .people
            .iter()
            .filter(|a| a.hp > 0 && a.home.is_some())
            .flat_map(|a| &a.business.waiting)
            .filter_map(|d| {
                let item = d.parts.iter().find(|(k, n)| {
                    d.held.get(*k).copied().unwrap_or(0) < **n && village_makes(k)
                })?;
                Some((d.since, item.0.clone(), d.name.clone()))
            })
            .collect();
        asked.sort_by_key(|(since, ..)| *since);
        let mut seen = std::collections::BTreeSet::new();
        asked.retain(|(_, item, _)| seen.insert(item.clone()));
        let turn = self.village.turn.wrapping_add(1) / 2;
        let k = turn.checked_rem(asked.len())?;
        let (_, item, name) = asked.swap_remove(k);
        Some((item, name))
    }
}

#[cfg(test)]
mod tests;
