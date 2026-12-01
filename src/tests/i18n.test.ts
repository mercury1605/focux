// @vitest-environment jsdom
import { expect, test } from "vitest";
import "./setup";

const { t } = await import("../services/i18n");

test("messages resolve per language", () => {
  expect(t("search.noResults", "en")).toBe("No results found");
  expect(t("search.noResults", "vi")).toBe("Không có kết quả");
});
