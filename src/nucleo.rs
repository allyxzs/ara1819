//! ARA 1819 Hotel Stay Planner core: true nightly cost, stay score, warnings.
#[derive(Clone, Debug)]
pub struct Hotel {
    pub name: String,
    pub nightly: f64,
    pub fees: f64,
    pub tax_pct: f64,
    pub distance_km: f64,
    pub rating: f64,
    pub breakfast: bool,
    pub free_cancel_days: i64, // -1 = non-refundable
}

#[derive(Clone, Debug)]
pub struct Card {
    pub name: String,
    pub score: f64,
    pub price: f64,
    pub headline: String,
    pub metrics: Vec<(String, String)>,
    pub flags: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Result_ {
    pub cards: Vec<Card>,
    pub extra: Vec<(String, String)>,
    pub best: String,
    pub avg_score: f64,
}

pub fn demo_hotels() -> Vec<Hotel> {
    vec![
        Hotel { name: "Hotel Aurora Central".into(), nightly: 180.0, fees: 18.0, tax_pct: 12.0, distance_km: 0.4, rating: 4.6, breakfast: true, free_cancel_days: 3 },
        Hotel { name: "Pousada Vista Mar".into(), nightly: 140.0, fees: 10.0, tax_pct: 10.0, distance_km: 1.2, rating: 4.3, breakfast: true, free_cancel_days: 7 },
        Hotel { name: "Airport Sleep Inn".into(), nightly: 95.0, fees: 30.0, tax_pct: 15.0, distance_km: 8.5, rating: 3.9, breakfast: false, free_cancel_days: -1 },
        Hotel { name: "Boutique Jardim".into(), nightly: 260.0, fees: 25.0, tax_pct: 12.0, distance_km: 0.8, rating: 4.9, breakfast: true, free_cancel_days: 5 },
        Hotel { name: "Budget Stay Rodovia".into(), nightly: 75.0, fees: 5.0, tax_pct: 10.0, distance_km: 4.2, rating: 3.6, breakfast: false, free_cancel_days: 1 },
    ]
}

pub fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
pub fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn true_night(h: &Hotel) -> f64 {
    round2((h.nightly + h.fees) * (1.0 + h.tax_pct / 100.0))
}

pub fn score(h: &Hotel) -> f64 {
    let cancel = if h.free_cancel_days < 0 {
        0.0
    } else {
        (h.free_cancel_days.min(7) as f64) / 7.0 * 20.0
    };
    let s = h.rating / 5.0 * 35.0
        + (25.0 - h.distance_km / 5.0 * 25.0).max(0.0)
        + cancel
        + if h.breakfast { 10.0 } else { 0.0 }
        + (10.0 - true_night(h) / 40.0).max(0.0);
    round1(s.clamp(0.0, 100.0))
}

pub fn flags(h: &Hotel) -> Vec<String> {
    let mut f = Vec::new();
    if h.free_cancel_days < 0 { f.push("non_refundable".into()); }
    if h.distance_km > 3.0 { f.push("far".into()); }
    if h.nightly > 0.0 && h.fees > h.nightly * 0.25 { f.push("high_fees".into()); }
    if !h.breakfast { f.push("no_breakfast".into()); }
    f
}

fn yn(b: bool) -> String { if b { "yes".into() } else { "no".into() } }

pub fn analyze(hotels: &[Hotel]) -> Result<Result_, String> {
    if hotels.is_empty() { return Err("no hotels".into()); }
    let mut cards: Vec<Card> = hotels.iter().map(|h| {
        let t = true_night(h);
        Card {
            name: h.name.clone(), score: score(h), price: t,
            headline: format!("{} true/night · {} km · rating {}", t, h.distance_km, h.rating),
            metrics: vec![
                ("nightly".into(), format!("{}", h.nightly)),
                ("fees".into(), format!("{}", h.fees)),
                ("true_night".into(), format!("{:.2}", t)),
                ("total3".into(), format!("{:.2}", round2(t * 3.0))),
                ("distance".into(), format!("{} km", h.distance_km)),
                ("rating".into(), format!("{}", h.rating)),
                ("breakfast".into(), yn(h.breakfast)),
                ("free_cancel".into(), if h.free_cancel_days < 0 { "none".into() } else { format!("{}", h.free_cancel_days) }),
            ],
            flags: flags(h),
        }
    }).collect();
    cards.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
    let cheapest = hotels.iter().min_by(|x, y| true_night(x).partial_cmp(&true_night(y)).unwrap()).unwrap();
    let refundable = hotels.iter().filter(|h| h.free_cancel_days >= 0).count();
    let avg = round1(cards.iter().map(|c| c.score).sum::<f64>() / cards.len() as f64);
    Ok(Result_ {
        best: cards[0].name.clone(), avg_score: avg, cards,
        extra: vec![
            ("cheapest".into(), cheapest.name.clone()),
            ("refundable".into(), format!("{}/{}", refundable, hotels.len())),
        ],
    })
}

pub fn demo() -> Result_ { analyze(&demo_hotels()).unwrap() }
