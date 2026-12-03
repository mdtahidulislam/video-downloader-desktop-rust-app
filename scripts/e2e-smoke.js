// End-to-end smoke check that runs INSIDE the real app window (test tooling, not app code).
//
// It presses the same buttons a person would, against the real backend, a real yt-dlp and
// the real network, and prints what it sees to the terminal as `e2e: ...` lines.
//
// Run from the repository root (debug builds only; see src-tauri/src/e2e.rs):
//
//   VD_E2E_SCRIPT="$PWD/scripts/e2e-smoke.js" cargo tauri dev
//
// Under `cargo tauri dev` the page comes from Trunk's dev server, so the app's Content
// Security Policy is not applied. To check the policy too, run a build that embeds the
// page but keeps this debug hook:
//
//   cargo tauri build --debug --no-bundle -- -j 2
//   VD_E2E_SCRIPT="$PWD/scripts/e2e-smoke.js" target/debug/video-downloader
//
// The last line printed is `E2E PASSED` or `E2E FAILED: <reason>`.

(async () => {
  // ---- what to test -------------------------------------------------------------------
  const LINK = "https://www.youtube.com/watch?v=jNQXAC9IVRw"; // 19-second public clip
  // A new folder for every run, created by the engine. yt-dlp skips a file that is already
  // there, and a skipped download shows no progress, which this check would call a failure.
  const SAVE_TO = `/tmp/vd-e2e-smoke/${Date.now()}`;
  // --------------------------------------------------------------------------------------

  const say = (message) => window.__TAURI__.event.emit("e2e-log", message);
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const all = (selector) => [...document.querySelectorAll(selector)];
  const button = (label) => all("button").find((b) => b.textContent.trim() === label);
  const status = () => all("main > p")[0]?.textContent.trim() ?? "";
  const logLines = () => (all("pre")[0]?.textContent ?? "").trim().split("\n").filter(Boolean);
  const type = (input, value) => {
    input.value = value;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  };
  const choose = (label) => {
    const select = all("select")[0];
    select.value = label;
    select.dispatchEvent(new Event("change", { bubbles: true }));
  };

  // Every status line the UI shows, in order. An observer is used instead of polling
  // because a small file can go from "Downloading... 40%" to "Done" faster than any poll.
  const seen = [];
  const record = () => {
    if (seen.at(-1) !== status()) seen.push(status());
  };
  new MutationObserver(record).observe(document.body, { subtree: true, childList: true, characterData: true });

  // Waits until `done()` is true and returns the status lines shown since the call.
  const waitFor = async (what, done, timeoutMs) => {
    const from = seen.length;
    const started = Date.now();
    while (!done(status())) {
      if (Date.now() - started > timeoutMs) throw new Error(`timed out waiting for ${what}; status was "${status()}"`);
      await sleep(50);
    }
    record();
    return seen.slice(from);
  };
  const idle = (now) => !button("Download").disabled && now !== "Checking..." && !now.startsWith("Updating");

  // Content Security Policy. `new Function` is something the policy forbids, so trying it
  // shows whether the webview enforces the policy. The probe is itself a violation, so it
  // runs (and its report is allowed to arrive) before violations start being collected.
  const policy = (await fetch(location.href)).headers.get("content-security-policy");
  let evalBlocked = false;
  try {
    new Function("return 1")();
  } catch {
    evalBlocked = true;
  }
  await sleep(300);
  const violations = [];
  document.addEventListener("securitypolicyviolation", (event) => {
    violations.push(`${event.violatedDirective} blocked ${event.blockedURI || "inline code"}`);
  });

  const download = async (quality) => {
    choose(quality);
    await sleep(100);
    const from = seen.length;
    button("Download").click();
    await waitFor(`${quality} to start`, () => button("Download").disabled, 5_000);
    await waitFor(`${quality} to finish`, idle, 180_000);
    const shown = seen.slice(from);
    const sawPercent = shown.some((s) => /^Downloading\.\.\. \d/.test(s));
    await say(`${quality}: final status "${status()}", bar ${all("progress")[0].value}, ` +
      `statuses: ${JSON.stringify(shown)}`);
    if (status() !== "Done") throw new Error(`${quality} ended as "${status()}": ${logLines().slice(-2).join(" | ")}`);
    if (!sawPercent) throw new Error(`${quality} finished without showing any percentage`);
  };

  try {
    await waitFor("the app to appear", () => all("button").length >= 4 && all("input")[1]?.value !== "", 20_000);
    await say(`started; default folder "${all("input")[1].value}"; startup log: ${JSON.stringify(logLines())}`);
    await say(`content security policy: ${policy ?? "none (expected under cargo tauri dev)"}; ` +
      `eval is ${evalBlocked ? "blocked" : "allowed"}`);
    if (policy && !evalBlocked) throw new Error("a Content Security Policy is sent but the webview does not enforce it");

    type(all("input")[0], LINK);
    await sleep(100);
    button("Check quality").click();
    await waitFor("the check to start", (now) => now === "Checking...", 5_000);
    await waitFor("the check to finish", idle, 90_000);
    const options = all("option").map((o) => o.textContent.trim());
    await say(`check quality: status "${status()}", title "${all("fieldset p")[0].textContent}", options ${JSON.stringify(options)}`);
    if (status() !== "Ready") throw new Error(`check quality ended as "${status()}": ${logLines().at(-1)}`);

    type(all("input")[1], SAVE_TO);
    await sleep(100);
    const heights = options.filter((o) => /^\d+p$/.test(o));
    await download(heights.at(-1)); // the smallest video the site offers
    await download("Audio only (MP3)");

    button("Update downloader engine").click();
    await waitFor("the update to start", (now) => now.startsWith("Updating"), 5_000);
    await waitFor("the update to finish", idle, 120_000);
    await say(`update engine: status "${status()}", log tail: ${JSON.stringify(logLines().slice(-3))}`);
    if (status() !== "Downloader engine is up to date") throw new Error(`update ended as "${status()}"`);

    if (violations.length > 0) throw new Error(`the page broke its Content Security Policy: ${violations.join("; ")}`);

    await say("E2E PASSED");
  } catch (error) {
    await say(`E2E FAILED: ${error.message ?? error}`);
  }
})();
