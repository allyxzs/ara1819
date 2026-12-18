use crate::nucleo::Result_;

pub fn grafico_svg(r: &Result_) -> String {
    let mut bars = String::new();
    for (i, c) in r.cards.iter().enumerate() {
        let y = 70 + i * 56;
        let w = c.score * 5.2;
        bars += &format!(
            "<text x=\"24\" y=\"{}\" fill=\"#f7e8f0\" font-size=\"17\">{}</text><rect x=\"24\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"11\" fill=\"#f9a8d4\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#ffffff\" font-size=\"16\" font-weight=\"bold\">{}</text>",
            y, c.name, y + 8, w, 36.0 + w, y + 25, c.score);
    }
    let h = 90 + r.cards.len() * 56;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 {0}\" width=\"640\" height=\"{0}\"><rect width=\"640\" height=\"{0}\" rx=\"24\" fill=\"#0a0f14\"/><text x=\"24\" y=\"42\" fill=\"#ffffff\" font-size=\"24\" font-weight=\"bold\">ARA 1819 · stay score</text>{1}</svg>\n", h, bars)
}
