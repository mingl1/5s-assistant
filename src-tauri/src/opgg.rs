use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

pub const SUPPORTED_REGIONS: &[&str] = &[
    "na", "euw", "eune", "kr", "jp", "br", "lan", "las", "oce", "tr", "ru", "ph", "sg", "th",
    "tw", "vn", "me",
];

pub fn platform_to_opgg_region(platform: &str) -> Option<&'static str> {
    match platform.trim().to_ascii_uppercase().as_str() {
        "NA" | "NA1" => Some("na"),
        "EUW" | "EUW1" => Some("euw"),
        "EUNE" | "EUN1" => Some("eune"),
        "KR" => Some("kr"),
        "JP" | "JP1" => Some("jp"),
        "BR" | "BR1" => Some("br"),
        "LAN" | "LA1" => Some("lan"),
        "LAS" | "LA2" => Some("las"),
        "OCE" | "OC1" => Some("oce"),
        "TR" | "TR1" => Some("tr"),
        "RU" => Some("ru"),
        "PH" | "PH2" => Some("ph"),
        "SG" | "SG2" => Some("sg"),
        "TH" | "TH2" => Some("th"),
        "TW" | "TW2" => Some("tw"),
        "VN" | "VN2" => Some("vn"),
        "ME" | "ME1" => Some("me"),
        _ => None,
    }
}

pub fn normalize_region(input: &str) -> String {
    if let Some(mapped) = platform_to_opgg_region(input) {
        return mapped.to_string();
    }
    let lower = input.trim().to_ascii_lowercase();
    if SUPPORTED_REGIONS.contains(&lower.as_str()) {
        return lower;
    }
    "na".to_string()
}

pub fn build_multi_opgg_url(region: &str, riot_ids: &[String]) -> Option<String> {
    let mut seen = HashSet::new();
    let cleaned: Vec<String> = riot_ids
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .filter(|s| seen.insert(s.to_lowercase()))
        .collect();

    if cleaned.is_empty() {
        return None;
    }

    let slug = normalize_region(region);
    let joined = cleaned.join(",");
    let encoded = urlencoding::encode(&joined);
    Some(format!(
        "https://www.op.gg/multisearch/{slug}?summoners={encoded}"
    ))
}

pub fn build_profile_opgg_url(region: &str, riot_id: &str) -> Option<String> {
    let trimmed = riot_id.trim();
    if trimmed.is_empty() {
        return None;
    }
    let slug = normalize_region(region);
    if let Some((game_name, tag_line)) = trimmed.split_once('#') {
        let g = game_name.trim();
        let t = tag_line.trim();
        if g.is_empty() || t.is_empty() {
            return None;
        }
        let encoded_g = urlencoding::encode(g);
        let encoded_t = urlencoding::encode(t);
        return Some(format!(
            "https://www.op.gg/summoners/{slug}/{encoded_g}-{encoded_t}"
        ));
    }
    None
}

fn lobby_suffix_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\s*(?:joined the lobby|joined the room|left the lobby|left the room|a rejoint le salon|ist der lobby beigetreten|se unió a la sala|entrou no saguão|님이 로비에 참가하셨습니다\.?|がロビーに参加しました。?)\s*$",
        )
        .expect("valid lobby suffix regex")
    })
}

fn riot_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // Matches Riot ID game names (1..=32 chars, allowing Unicode & internal spaces)
        // followed by optional spaces, '#', and a 2..=6 char alphanumeric tagline.
        Regex::new(r"([^\r\n,;\t#|]+?)\s*#\s*([A-Za-z0-9]{2,6})\b").expect("valid riot id regex")
    })
}

/// Parses copied Riot IDs from Ranked 5s click-to-copy, lobby chat join messages,
/// comma-separated lists, or newline-separated lists.
pub fn parse_pasted_igns(raw: &str) -> Vec<String> {
    let mut results = Vec::new();
    let mut seen = HashSet::new();

    for line in raw.lines() {
        let stripped = lobby_suffix_regex().replace(line.trim(), "");
        let cleaned_line = stripped.trim();
        if cleaned_line.is_empty() {
            continue;
        }

        // First split by commas/semicolons/tabs when multiple Riot IDs are on one line
        let mut matched_any = false;
        for segment in cleaned_line.split([',', ';', '\t']) {
            let seg = segment.trim();
            if seg.is_empty() {
                continue;
            }
            for caps in riot_id_regex().captures_iter(seg) {
                let raw_name = caps.get(1).map(|m| m.as_str()).unwrap_or("").trim();
                let tag = caps.get(2).map(|m| m.as_str()).unwrap_or("").trim();
                // Strip leading bullets/numbering like "1. " or "- " or "Enemy 1: "
                let name = strip_leading_prefix(raw_name);
                if name.is_empty() || tag.is_empty() {
                    continue;
                }
                let formatted = format!("{name}#{tag}");
                let key = formatted.to_lowercase();
                if seen.insert(key) {
                    results.push(formatted);
                }
                matched_any = true;
            }
        }

        if !matched_any {
            // Fallback: if a line had a lobby suffix stripped and no `#tag`, ignore plain chat prose
            // unless it looks like a short single-line pasted summoner token without sentence spaces.
            continue;
        }
    }

    results
}

fn strip_leading_prefix(s: &str) -> String {
    let mut cur = s.trim();
    // Strip common bullet / list prefixes ("1. ", "1) ", "- ", "• ")
    let bytes = cur.as_bytes();
    if bytes.len() >= 2 && (bytes[0] == b'-' || bytes[0] == b'*') && bytes[1] == b' ' {
        cur = cur[2..].trim();
    } else if let Some(rest) = cur.strip_prefix("• ") {
        cur = rest.trim();
    } else {
        static NUM_PREFIX: OnceLock<Regex> = OnceLock::new();
        let re = NUM_PREFIX.get_or_init(|| {
            Regex::new(r"(?i)^(?:\d{1,2}[.)]\s+|(?:top|jgl|jg|jungle|mid|middle|bot|adc|sup|supp|support)\s*[:\-]\s*)")
                .expect("valid prefix regex")
        });
        let replaced = re.replace(cur, "");
        return replaced
            .trim()
            .trim_matches(['"', '\'', '`', '(', ')', '[', ']'])
            .trim()
            .to_string();
    }
    cur.trim_matches(['"', '\'', '`', '(', ')', '[', ']']).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_riot_platforms_to_opgg_regions() {
        let cases = [
            ("NA1", "na"),
            ("euw1", "euw"),
            ("EUN1", "eune"),
            ("KR", "kr"),
            ("JP1", "jp"),
            ("BR1", "br"),
            ("LA1", "lan"),
            ("LA2", "las"),
            ("OC1", "oce"),
            ("TR1", "tr"),
            ("RU", "ru"),
            ("PH2", "ph"),
            ("SG2", "sg"),
            ("TH2", "th"),
            ("TW2", "tw"),
            ("VN2", "vn"),
            ("ME1", "me"),
        ];
        for (platform, expected) in cases {
            assert_eq!(platform_to_opgg_region(platform), Some(expected));
        }
        assert_eq!(platform_to_opgg_region("UNKNOWN"), None);
        assert_eq!(normalize_region("EUW1"), "euw");
        assert_eq!(normalize_region("bad"), "na");
    }

    #[test]
    fn builds_encoded_multi_opgg_url() {
        let ids = vec![
            "Hide on bush#KR1".to_string(),
            "Faker#KR1".to_string(),
            "Hide on bush#KR1".to_string(), // duplicate
        ];
        let url = build_multi_opgg_url("KR", &ids).unwrap();
        assert_eq!(
            url,
            "https://www.op.gg/multisearch/kr?summoners=Hide%20on%20bush%23KR1%2CFaker%23KR1"
        );
    }

    #[test]
    fn builds_individual_profile_url() {
        let url = build_profile_opgg_url("na1", "Hide on bush#NA1").unwrap();
        assert_eq!(
            url,
            "https://www.op.gg/summoners/na/Hide%20on%20bush-NA1"
        );
    }

    #[test]
    fn parses_ranked5s_copied_igns_and_lobby_chat() {
        let input = r#"
            SolarBacca #NA1 joined the lobby
            Agurin#EUW joined the lobby
            Hide on bush#KR1, CoreJJ#NA1
            5. 무적#KR1
            Top: Bwipo#NA1
            SolarBacca#NA1
        "#;
        let parsed = parse_pasted_igns(input);
        assert_eq!(
            parsed,
            vec![
                "SolarBacca#NA1",
                "Agurin#EUW",
                "Hide on bush#KR1",
                "CoreJJ#NA1",
                "무적#KR1",
                "Bwipo#NA1",
            ]
        );
    }

    #[test]
    fn ignores_empty_or_non_riot_id_chat() {
        let input = "hey guys glhf\nlet's ban draven";
        assert!(parse_pasted_igns(input).is_empty());
        assert_eq!(build_multi_opgg_url("na", &[]), None);
    }
}
