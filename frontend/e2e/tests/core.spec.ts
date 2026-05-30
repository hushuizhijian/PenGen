import { test, expect } from "@playwright/test";

test.describe("PenGen 核心流程", () => {
  test("首页加载正常", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("text=我的项目")).toBeVisible();
  });

  test("知识库页面可访问", async ({ page }) => {
    await page.goto("/knowledge");
    await expect(page.locator("text=知识库")).toBeVisible();
  });

  test("新建项目模态框可打开", async ({ page }) => {
    await page.goto("/");
    await page.click("text=新建项目");
    await expect(page.locator("[role=dialog]")).toBeVisible();
  });

  test("设置模态框可通过工具栏打开", async ({ page }) => {
    await page.goto("/");
    const settingsBtn = page.locator("[aria-label='设置']");
    await settingsBtn.click();
    await expect(page.locator("[role=dialog]")).toBeVisible();
  });

  test("LLM 控制台可通过侧边栏打开", async ({ page }) => {
    await page.goto("/");
    const llmBtn = page.locator("text=LLM 控制台");
    await llmBtn.click();
    await expect(page.locator("text=引擎管理")).toBeVisible();
  });

  test("写作工作台可访问", async ({ page }) => {
    await page.goto("/projects/test-project-id");
    await expect(page.locator("text=论文大纲")).toBeVisible();
  });

  test("引用管理页面可访问", async ({ page }) => {
    await page.goto("/projects/test-project-id/citations");
    await expect(page.locator("text=引用管理")).toBeVisible();
  });

  test("质量监控页面可访问", async ({ page }) => {
    await page.goto("/projects/test-project-id/quality");
    await expect(page.locator("text=质量监控")).toBeVisible();
  });
});