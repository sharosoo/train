import { expect, test } from "@playwright/test";

test("macro smoke flow covers login-search-select-run and action stubs", async ({ page }) => {
  await page.goto("/#login");

  await expect(page).toHaveURL(/#login$/);
  await expect(page.locator(".page--login .page-title")).toHaveText("로그인");

  await page.locator("#goto-settings").click();
  await expect(page).toHaveURL(/#settings$/);

  await page.locator("#settings-login-id").fill("1111111111");
  await page.locator("#settings-login-pw").fill("pw1234");
  await page.locator("#settings-login-save").click();
  await expect(page.locator("#settings-login-status")).toContainText("저장 실패 (오프라인 모드)");

  await page.locator("#settings-back").click();
  await expect(page).toHaveURL(/#login$/);

  await page.locator("#login-id").fill("1111111111");
  await page.locator("#login-pw").fill("pw1234");
  await page.locator("#login-submit").click();
  await expect(page).toHaveURL(/#search$/);

  await page.locator("#departure").fill("수서");
  await page.locator("#arrival").fill("부산");
  await page.locator("#date").fill("2026-03-01");
  await page.locator("#time").fill("06:00");
  await page.locator("#passengers").selectOption("2");
  await page.locator("#search-submit").click();

  await expect(page).toHaveURL(/#train-select$/);
  await expect(page.locator(".page--train-select .train-card")).toHaveCount(4);

  await page.locator('[data-train-index="0"]').click();
  await expect(page.locator('[data-train-index="0"]')).toHaveAttribute("aria-checked", "true");
  await page.locator('[data-train-index="1"]').click();
  await expect(page.locator(".page-subtitle")).toContainText("2개 선택");
  await page.locator("#to-payment").click();

  await expect(page).toHaveURL(/#payment$/);
  await expect(page.locator(".candidate-item")).toHaveCount(2);
  await page.locator("#confirm-payment").click();

  await expect(page).toHaveURL(/#confirmation$/);
  await expect(page.locator(".summary-value--highlight")).toContainText("RSV-");

  await page.locator("#view-detail").click();
  await expect(page).toHaveURL(/#reservation-detail$/);

  await page.locator('[data-action="pay"]').click();
  await expect(page.locator("#action-status")).toContainText("처리 실패");
});
