import { describe, expect, it } from "vitest";
import {
  buildMultiOpggUrl,
  buildProfileOpggUrl,
  normalizeRegion,
  parsePastedIgns,
} from "../opgg";

describe("OP.GG helpers", () => {
  it("normalizes Riot platform IDs and region slugs", () => {
    expect(normalizeRegion("NA1")).toBe("na");
    expect(normalizeRegion("euw1")).toBe("euw");
    expect(normalizeRegion("EUN1")).toBe("eune");
    expect(normalizeRegion("LA1")).toBe("lan");
    expect(normalizeRegion("LA2")).toBe("las");
    expect(normalizeRegion("OC1")).toBe("oce");
    expect(normalizeRegion("ME1")).toBe("me");
    expect(normalizeRegion("kr")).toBe("kr");
    expect(normalizeRegion("unknown")).toBe("na");
  });

  it("builds properly encoded Multi-OP.GG URLs and deduplicates", () => {
    const url = buildMultiOpggUrl("KR", [
      "Hide on bush#KR1",
      "Faker#KR1",
      "hide on bush#kr1",
    ]);
    expect(url).toBe(
      "https://www.op.gg/multisearch/kr?summoners=Hide%20on%20bush%23KR1%2CFaker%23KR1"
    );
    expect(buildMultiOpggUrl("na", [])).toBeNull();
  });

  it("builds individual OP.GG profile URLs", () => {
    expect(buildProfileOpggUrl("na1", "Hide on bush#NA1")).toBe(
      "https://www.op.gg/summoners/na/Hide%20on%20bush-NA1"
    );
    expect(buildProfileOpggUrl("na", "NoTagName")).toBeNull();
  });

  it("parses Ranked 5s copied IGNs, lobby join lines, and Unicode names", () => {
    const raw = [
      "SolarBacca #NA1 joined the lobby",
      "Blaber#NA1 joined the room",
      "Hide on bush#KR1, CoreJJ#NA1",
      "5. 무적#KR1",
      "Mid: APA#NA1",
      "random chat message without tag",
      "solarbacca#na1",
    ].join("\n");

    expect(parsePastedIgns(raw)).toEqual([
      "SolarBacca#NA1",
      "Blaber#NA1",
      "Hide on bush#KR1",
      "CoreJJ#NA1",
      "무적#KR1",
      "APA#NA1",
    ]);
  });
});
