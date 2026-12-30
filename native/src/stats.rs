pub const ROLES: [&str; 5] = ["Top", "Jungle", "Mid", "ADC", "Support"];
pub const SITES: [&str; 5] = ["LoLalytics", "U.GG", "OP.GG", "Coachless", "LoLTheory"];

pub fn build_url(name: &str, role: &str, site: &str) -> Result<String, &'static str> {
    let name = name.trim();
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || " '.-".contains(c)) {
        return Err("Use a champion name or ID, not a URL.");
    }
    let id: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
    let id = id.to_ascii_lowercase();
    let champion = match id.as_str() {
        "" => return Err("Enter a champion name or ID."),
        "monkeyking" => "wukong",
        "nunuandwillump" => "nunu",
        other => other,
    };
    let (short, long) = match role {
        "Top" => ("top", "top"),
        "Jungle" => ("jungle", "jungle"),
        "Mid" => ("mid", "middle"),
        "ADC" => ("adc", "bottom"),
        "Support" => ("support", "support"),
        _ => return Err("Select a role."),
    };
    Ok(match site {
        "LoLalytics" => format!("https://lolalytics.com/lol/{champion}/build/?lane={long}"),
        "U.GG" => format!("https://u.gg/lol/champions/{champion}/build/{short}"),
        "OP.GG" => format!("https://op.gg/lol/champions/{champion}/build/{short}"),
        "Coachless" => format!("https://coachless.gg/builds/{champion}?role={short}"),
        "LoLTheory" => format!("https://loltheory.gg/lol/champion/{champion}/build-runes/{long}"),
        _ => return Err("Select a statistics site."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_existing_site_routes() {
        let expected = [
            "https://lolalytics.com/lol/wukong/build/?lane=middle",
            "https://u.gg/lol/champions/wukong/build/mid",
            "https://op.gg/lol/champions/wukong/build/mid",
            "https://coachless.gg/builds/wukong?role=mid",
            "https://loltheory.gg/lol/champion/wukong/build-runes/middle",
        ];
        for (site, url) in SITES.into_iter().zip(expected) {
            assert_eq!(build_url("MonkeyKing", "Mid", site).unwrap(), url);
        }
    }

    #[test]
    fn normalizes_display_names_and_bottom_lane() {
        assert_eq!(build_url(" Kai'Sa ", "ADC", "LoLalytics").unwrap(),
                   "https://lolalytics.com/lol/kaisa/build/?lane=bottom");
    }

    #[test]
    fn rejects_empty_or_url_input() {
        for name in ["", " ... ", "../ahri", "https://example.org", "ahri?foo"] {
            assert!(build_url(name, "Top", "U.GG").is_err());
        }
    }
}
