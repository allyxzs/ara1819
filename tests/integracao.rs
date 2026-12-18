use ara1819::grafico::grafico_svg;
use ara1819::json::{parse_hotels, result_json};
use ara1819::nucleo::{analyze, demo, flags, score, true_night, Hotel};
use ara1819::web::PAGE;
use std::collections::HashSet;

fn hotel() -> Hotel {
    Hotel { name: "X".into(), nightly: 100.0, fees: 50.0, tax_pct: 10.0, distance_km: 9.0,
            rating: 3.0, breakfast: false, free_cancel_days: -1 }
}

#[test]
fn demo_ranking() {
    let r = demo();
    assert_eq!(r.cards.len(), 5);
    assert_eq!(r.best, r.cards[0].name);
    assert!(result_json(&r).contains("\"agente\":\"ara1819\""));
}

#[test]
fn true_cost_and_flags() {
    let h = hotel();
    assert_eq!(true_night(&h), 165.0);
    assert_eq!(flags(&h), vec!["non_refundable", "far", "high_fees", "no_breakfast"]);
    assert!(score(&h) < 40.0);
}

#[test]
fn parse_example_shape() {
    let hotels = parse_hotels("{\"hotels\":[{\"name\":\"Solo\",\"nightly\":120,\"fees\":10,\"tax_pct\":12,\"distance_km\":0.5,\"rating\":4.5,\"breakfast\":true,\"free_cancel_days\":3}]}").unwrap();
    assert_eq!(hotels.len(), 1);
    assert_eq!(analyze(&hotels).unwrap().best, "Solo");
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(&demo()), grafico_svg(&demo()));
    assert!(grafico_svg(&demo()).contains("stay score"));
}

fn keys(lang: &str) -> HashSet<String> {
    let pat = format!("{}:{{", lang);
    let start = PAGE.find(&pat).unwrap() + pat.len();
    let block = &PAGE[start..PAGE[start..].find('}').unwrap() + start];
    block.split(',').filter_map(|kv| {
        let k = kv.split(':').next()?.trim().trim_matches('\'');
        if k.is_empty() { None } else { Some(k.to_string()) }
    }).collect()
}

#[test]
fn i18n_parity_and_selector() {
    let (en, pt, es) = (keys("en"), keys("pt"), keys("es"));
    assert!(en.len() > 20);
    assert_eq!(en, pt);
    assert_eq!(en, es);
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1819-lang"] {
        assert!(PAGE.contains(s), "missing {}", s);
    }
}

#[test]
fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
