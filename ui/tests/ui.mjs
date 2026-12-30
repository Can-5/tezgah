// Drives the built interface in a browser, with a stand-in for the Rust side.
// Usage: pnpm build && node tests/ui.mjs [folder for screenshots]
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";
import { preview } from "vite";

const shots = process.argv[2];
const server = await preview({ preview: { port: 1431, strictPort: true }, logLevel: "error" });
const browser = await chromium.launch();

/** Runs in the page before the interface does. */
function standIn(start) {
  const day = 86400, now = Math.floor(Date.now() / 1000), GB = 1e9, home = "/home/ada";
  const repo = (r) => ({ state: "repo", inside: null, branch: "main", remote: "https://github.com/ada/x.git", commits: true, unpushed: [], unpushed_total: 0, changed: [], changed_total: 0, untracked: [], untracked_total: 0, stashes: 0, ...r });
  const project = (name, risk, git, work, left, days, more = {}) => {
    const path = `${home}/Projeler/${name}`;
    const leftovers = left.map(([n, kind, bytes]) => ({ path: `${path}/${n}`, name: n, kind, bytes: bytes * GB }));
    return { path, name, risk, git, work_bytes: work * GB, files: 40, leftovers, compressed: true, last_activity: now - days * day, secrets: [], unreadable: 0, ...more };
  };
  const commits = (n) => Array.from({ length: n }, (_, i) => ({ id: `a${i}`, subject: ["Kıyı çizgisini düzelt", "Add tide tables", "Faster tile loading"][i % 3], time: now - i * day }));
  const all = [
    project("deniz-haritası", "only_here", { state: "none" }, 0.4, [["target", "build", 21]], 3, { secrets: [".env", "it's $(touch ran)/.env"] }),
    project("kuş-günlüğü", "only_here", repo({ remote: null, unpushed: commits(13), unpushed_total: 13 }), 0.1, [["node_modules", "packages", 0.6]], 45),
    project("tide-server", "unpushed", repo({ unpushed: commits(12), unpushed_total: 12, changed: ["src/main.rs"], changed_total: 1, stashes: 1 }), 0.9, [["target", "build", 9.4], ["web/node_modules", "packages", 0.8]], 1),
    project("fener", "uncommitted", repo({ untracked: ["notlar.md", "taslak/"], untracked_total: 2 }), 2.2, [["target", "build", 4.8]], 0),
    project("old-compass", "unknown", { state: "failed", message: "fatal: detected dubious ownership in repository" }, 0.2, [], 420),
    project("pusula", "safe", repo({}), 6.1, [["target", "build", 5.2]], 92),
    ...Array.from({ length: 14 }, (_, i) => project(`liman-${i + 1}`, "safe", repo({}), 0.02, [["node_modules", "packages", 0.05]], 10 + i)),
  ];
  const callbacks = {};
  let settings = { roots: start.roots, hidden: [], language: start.language };
  window.calls = [];
  const answers = {
    "plugin:event|listen": (a) => (window.found = callbacks[a.handler], 1),
    initial: () => ({ settings, home, suggestions: [`${home}/Projeler`], version: "0.1.0", system: start.system ?? "linux" }),
    scan: async ({ scan }) => {
      if (start.fail) throw "disk is on fire";
      const list = settings.roots.length && !start.empty ? all : [];
      for (const p of list) window.found({ payload: { scan, total: list.length, project: structuredClone(p) } });
      return true;
    },
    use_root: ({ folder }) => (settings = { ...settings, roots: [folder] }),
    add_root: () => null,
    drop_root: () => (settings = { ...settings, roots: [] }),
    set_hidden: ({ project, hidden }) => (settings = { ...settings, hidden: hidden ? [project] : [] }),
    set_language: ({ language }) => (settings = { ...settings, language }),
    remove: ({ path }) => {
      if (path.includes("tide-server/target")) throw { code: "in_use", detail: "cargo" };
      return all.flatMap((p) => p.leftovers).find((l) => l.path === path).bytes;
    },
    open: () => null,
  };
  let id = 0;
  window.__TAURI_INTERNALS__ = {
    transformCallback: (f) => (callbacks[++id] = f, id),
    invoke: async (name, args) => {
      window.calls.push([name, args]);
      return answers[name](args ?? {});
    },
  };
}

const problems = [];
async function open({ width = 1200, height = 800, dark = false, roots = ["/home/ada/Projeler"], language = "tr", ...rest } = {}) {
  const context = await browser.newContext({ viewport: { width, height }, colorScheme: dark ? "dark" : "light", locale: "en-GB", permissions: ["clipboard-read", "clipboard-write"] });
  const page = await context.newPage();
  page.on("console", (m) => m.type() === "error" && problems.push(m.text()));
  page.on("pageerror", (e) => problems.push(String(e)));
  await page.addInitScript(standIn, { roots, language, ...rest });
  await page.goto("http://localhost:1431");
  await page.locator("h1").waitFor();
  return page;
}
const shot = (page, name) => shots && page.screenshot({ path: `${shots}/${name}.png` });
const calls = (page, name) => page.evaluate((n) => window.calls.filter((c) => c[0] === n).map((c) => c[1]), name);
const button = (page, name) => page.getByRole("button", { name, exact: true });
const tests = {
  async "first start leads to a scan"() {
    const page = await open({ roots: [] });
    await shot(page, "welcome");
    await button(page, "~/Projeler").click();
    await page.getByRole("heading", { name: "Bu disk bozulursa 5 projede iş kaybolur" }).waitFor();
    assert.equal(await page.locator(".row").count(), 20);
  },
  async "list, filters, search and sorting"() {
    const page = await open();
    const names = () => page.locator(".row .name").allInnerTexts();
    assert.deepEqual((await names()).slice(0, 5), ["deniz-haritası", "kuş-günlüğü", "tide-server", "fener", "old-compass"]);
    await page.getByRole("combobox").selectOption("leftovers");
    assert.deepEqual((await names()).slice(0, 3), ["deniz-haritası", "tide-server", "pusula"]);
    await page.getByRole("button", { name: /^Güvende/ }).click();
    assert.equal((await names()).length, 15);
    await page.getByRole("button", { name: /^Hepsi/ }).click();
    await page.keyboard.press("/");
    await page.keyboard.type("HARITASI");
    assert.deepEqual(await names(), ["deniz-haritası"]);
    await page.getByRole("searchbox").fill("yok böyle");
    await button(page, "Aramayı temizle").click();
    assert.equal((await names()).length, 20);
  },
  async "details, advice and copying"() {
    const page = await open();
    await page.locator(".row").first().click();
    await shot(page, "detail-light");
    const advice = await page.locator(".how pre").innerText();
    assert.match(advice, /^git init\n.*\n.*\ngh repo create deniz-haritasi --private --source=\. --push$/);
    // The advice runs for real, but for the last step, which needs an account.
    const folder = mkdtempSync(join(tmpdir(), "tezgah-"));
    mkdirSync(join(folder, "target"));
    mkdirSync(join(folder, "it's $(touch ran)"));
    for (const f of ["main.rs", "target/big", ".env", "it's $(touch ran)/.env"]) writeFileSync(join(folder, f), "x");
    writeFileSync(join(folder, ".gitignore"), "*.log");
    const who = { ...process.env, GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@t", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@t" };
    execFileSync("bash", ["-ec", advice.split("\n").slice(0, -1).join("\n")], { cwd: folder, env: who, stdio: "pipe" });
    const kept = execFileSync("git", ["ls-files"], { cwd: folder, encoding: "utf8" });
    rmSync(folder, { recursive: true });
    assert.equal(kept, ".gitignore\nmain.rs\n");
    await page.getByText("Parola ya da anahtar olabilir").waitFor();
    await button(page, "Kopyala").click();
    await button(page, "Kopyalandı").waitFor();
    assert.equal(await page.evaluate(() => navigator.clipboard.readText()), advice);
    await button(page, "Terminal aç").click();
    assert.deepEqual(await calls(page, "open"), [{ path: "/home/ada/Projeler/deniz-haritası", place: "terminal" }]);
    await page.keyboard.press("ArrowDown");
    await page.getByRole("heading", { name: "kuş-günlüğü" }).waitFor();
    assert.equal(await page.locator(".lines li").count(), 8);
    await button(page, "ve 5 tane daha").click();
    assert.equal(await page.locator(".lines li").count(), 13);
    await page.locator(".board button").first().click();
    await page.getByRole("heading", { name: "deniz-haritası" }).waitFor();
    await button(page, "Listeden gizle").click();
    assert.equal(await page.locator(".row").count(), 19);
  },
  async "nothing is deleted without a choice"() {
    const page = await open({ dark: true });
    await page.locator(".row").nth(2).click();
    await shot(page, "detail-dark");
    await page.locator(".legend button").click();
    await page.getByText("Bu disk dosyaları sıkıştırıyor").waitFor();
    assert.equal(await page.locator("dialog input:checked").count(), 0);
    assert.ok(await page.locator("button.danger").isDisabled());
    await button(page, "30 gündür dokunulmayanları seç").click();
    assert.equal(await page.locator("dialog input:checked").count(), 2);
    await shot(page, "clean-dark");
    await button(page, "Vazgeç").click();
    assert.deepEqual(await calls(page, "remove"), []);

    await page.locator(".detail").getByRole("button", { name: "Artıkları temizle" }).click();
    assert.equal(await page.locator("dialog input:checked").count(), 2);
    await button(page, "10,2 GB sil").click();
    await page.getByText("800 MB silindi.").waitFor();
    await page.getByText("cargo şu anda kullanıyor").waitFor();
    await button(page, "Kapat").click();
    assert.equal((await calls(page, "remove")).length, 2);
    assert.equal(await page.locator(".row").nth(2).locator(".dust-size").innerText(), "9,4 GB");
    assert.equal(await page.locator("article h2").innerText(), "tide-server");
    assert.equal(await page.locator(".sizes li").count(), 1);
  },
  async "folders, language, empty and error states"() {
    const page = await open();
    await button(page, "Klasörler").click();
    await page.locator("#language").selectOption("en");
    await page.getByText("Projects inside these folders are looked at.").waitFor();
    await shot(page, "folders");
    await button(page, "Take off the list").click();
    await page.keyboard.press("Escape");
    await page.getByRole("heading", { name: "Where do you keep your projects?" }).waitFor();
    const empty = await open({ empty: true, language: "system" });
    await empty.getByText("There are no projects in these folders.").waitFor();
    const failed = await open({ fail: true });
    await failed.getByRole("alert").waitFor();
    assert.match(await failed.getByRole("alert").innerText(), /disk is on fire/);
  },
  async "every width fits"() {
    for (const [width, height] of [[720, 520], [960, 700], [1200, 800], [1920, 1080]]) {
      const page = await open({ width, height, language: "en" });
      assert.ok((await page.locator(".list ul").boundingBox()).height > 90, `${width} px leaves no room for the list`);
      await page.locator(".row").nth(2).click();
      const over = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
      assert.equal(over, 0, `${width} px scrolls sideways`);
      await shot(page, `width-${width}`);
      if (width < 860) {
        await button(page, "Back to the list").click();
        assert.ok(await page.locator(".row").first().isVisible());
      }
      await page.locator(".legend button").click();
      const list = await page.locator(".choose").boundingBox();
      const foot = await page.locator("dialog footer").boundingBox();
      assert.ok(list.y + list.height <= foot.y && foot.y + foot.height < height, `${width} px: the buttons cover the list`);
    }
  },
};

let failed = 0;
await Promise.all(Object.entries(tests).map(async ([name, run]) => {
  try {
    await run();
    console.log(`ok    ${name}`);
  } catch (e) {
    failed++;
    console.log(`FAIL  ${name}\n${e.message}`);
  }
}));
if (problems.length) console.log("console:", problems);
await browser.close();
await server.close();
process.exit(failed || problems.length ? 1 : 0);
