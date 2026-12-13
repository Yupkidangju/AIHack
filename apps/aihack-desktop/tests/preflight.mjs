import { start } from "./host.mjs";

const ctx = await start("preflight");
try {
  await ctx.page.getByRole("button", { name: /^New game/ }).waitFor();
  console.log("WebView2 main window ready");
} finally {
  await ctx.close();
}
