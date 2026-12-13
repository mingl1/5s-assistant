import { OPGG_REGIONS } from "../types";

const PLATFORM_MAP: Record<string, string> = {
  NA: "na",
  NA1: "na",
  EUW: "euw",
  EUW1: "euw",
  EUNE: "eune",
  EUN1: "eune",
  KR: "kr",
  JP: "jp",
  JP1: "jp",
  BR: "br",
  BR1: "br",
  LAN: "lan",
  LA1: "lan",
  LAS: "las",
  LA2: "las",
  OCE: "oce",
  OC1: "oce",
  TR: "tr",
  TR1: "tr",
  RU: "ru",
  PH: "ph",
  PH2: "ph",
  SG: "sg",
  SG2: "sg",
  TH: "th",
  TH2: "th",
  TW: "tw",
  TW2: "tw",
  VN: "vn",
  VN2: "vn",
  ME: "me",
  ME1: "me",
};

const VALID_SLUGS = new Set(OPGG_REGIONS.map((r) => r.slug));

const LOBBY_SUFFIX_RE =
  /\s*(?:joined the lobby|joined the room|left the lobby|left the room|a rejoint le salon|ist der lobby beigetreten|se unió a la sala|entrou no saguão|님이 로비에 참가하셨습니다\.?|がロビーに参加しました。?)\s*$/i;

const LEADING_PREFIX_RE =
  /^(?:[-*•]\s+|\d{1,2}[.)]\s+|(?:top|jgl|jg|jungle|mid|middle|bot|adc|sup|supp|support)\s*[:-]\s*)/i;

const RIOT_ID_RE = /([^\r\n,;\t#|]+?)\s*#\s*([A-Za-z0-9]{2,6})\b/g;

export function normalizeRegion(input: string): string {
  const upper = input.trim().toUpperCase();
  if (PLATFORM_MAP[upper]) {
    return PLATFORM_MAP[upper];
  }
  const lower = input.trim().toLowerCase();
  if (VALID_SLUGS.has(lower)) {
    return lower;
  }
  return "na";
}

export function buildMultiOpggUrl(
  region: string,
  riotIds: string[]
): string | null {
  const seen = new Set<string>();
  const cleaned: string[] = [];
  for (const raw of riotIds) {
    const trimmed = raw.trim();
    if (!trimmed) continue;
    const key = trimmed.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    cleaned.push(trimmed);
  }
  if (cleaned.length === 0) return null;
  const slug = normalizeRegion(region);
  const encoded = encodeURIComponent(cleaned.join(","));
  return `https://www.op.gg/multisearch/${slug}?summoners=${encoded}`;
}

export function buildProfileOpggUrl(
  region: string,
  riotId: string
): string | null {
  const trimmed = riotId.trim();
  const hashIdx = trimmed.indexOf("#");
  if (hashIdx <= 0) return null;
  const gameName = trimmed.slice(0, hashIdx).trim();
  const tagLine = trimmed.slice(hashIdx + 1).trim();
  if (!gameName || !tagLine) return null;
  const slug = normalizeRegion(region);
  return `https://www.op.gg/summoners/${slug}/${encodeURIComponent(gameName)}-${encodeURIComponent(tagLine)}`;
}

export function parsePastedIgns(raw: string): string[] {
  const results: string[] = [];
  const seen = new Set<string>();

  for (const line of raw.split(/\r?\n/)) {
    const cleanedLine = line.trim().replace(LOBBY_SUFFIX_RE, "").trim();
    if (!cleanedLine) continue;

    for (const segment of cleanedLine.split(/[,;\t]/)) {
      const seg = segment.trim();
      if (!seg) continue;

      RIOT_ID_RE.lastIndex = 0;
      let match: RegExpExecArray | null;
      while ((match = RIOT_ID_RE.exec(seg)) !== null) {
        const rawName = match[1].trim().replace(LEADING_PREFIX_RE, "");
        const name = rawName.replace(/^["'`([\s]+|["'`)\]\s]+$/g, "").trim();
        const tag = match[2].trim();
        if (!name || !tag) continue;
        const formatted = `${name}#${tag}`;
        const key = formatted.toLowerCase();
        if (!seen.has(key)) {
          seen.add(key);
          results.push(formatted);
        }
      }
    }
  }

  return results;
}
