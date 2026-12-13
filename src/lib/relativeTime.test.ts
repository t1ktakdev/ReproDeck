import { afterEach, expect, it, vi } from "vitest";
import { relativeTime } from "./format";

afterEach(() => { vi.restoreAllMocks(); });

it("keeps locale and relative-time buckets accurate across rerenders", () => {
  const now = 1_800_000_000;
  vi.spyOn(Date, "now").mockReturnValue(now * 1000);
  for (const locale of ["ru", "en", "de", "es", "fr", "ru", "en"]) {
    const expected = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
    expect(relativeTime(now - 59, locale)).toBe(expected.format(-59, "second"));
    expect(relativeTime(now - 60, locale)).toBe(expected.format(-1, "minute"));
    expect(relativeTime(now - 3600, locale)).toBe(expected.format(-1, "hour"));
    expect(relativeTime(now - 86400, locale)).toBe(expected.format(-1, "day"));
  }
});
