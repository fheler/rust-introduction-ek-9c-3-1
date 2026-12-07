const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { createServer } = require("node:http");
const { extname, join, resolve } = require("node:path");
const { chromium } = require("playwright-core");

async function play(url) {
    const browser = await chromium.launch({
        ...(process.env.BROWSER_EXECUTABLE ? { executablePath: process.env.BROWSER_EXECUTABLE } : { channel: "chrome" }),
        headless: true,
    });
    const errors = [];
    function monitor(page) {
        page.on("pageerror", error => errors.push(error.message));
        page.on("response", response => {
            if (response.status() >= 400 && !response.url().endsWith("/favicon.ico")) {
                errors.push(`HTTP ${response.status()} for ${response.url()}`);
            }
        });
    }

    try {
        const desktop = await browser.newPage({ viewport: { width: 1200, height: 900 } });
        monitor(desktop);
        await desktop.goto(url);
        await desktop.waitForFunction(() => /^[IOTSZJL]$/.test(document.querySelector("#next").textContent));
        const snapshot = () => desktop.locator("#game").evaluate(canvas => canvas.toDataURL());
        const beforeMove = await snapshot();
        await desktop.keyboard.press("ArrowLeft");
        await desktop.waitForFunction(before => document.querySelector("#game").toDataURL() !== before, beforeMove);

        await desktop.keyboard.press("p");
        await desktop.waitForFunction(() => document.querySelector("#pause").textContent === "Resume");
        const paused = await snapshot();
        await desktop.keyboard.press("ArrowRight");
        await desktop.waitForTimeout(900);
        assert.equal(await snapshot(), paused, "Gravity and movement should stop while paused");
        await desktop.getByRole("button", { name: "Resume" }).click();
        await desktop.waitForFunction(() => document.querySelector("#pause").textContent === "Pause");

        await desktop.locator("audio").evaluate(audio => {
            audio.dataset.playCount = "0";
            audio.addEventListener("play", () => audio.dataset.playCount = String(Number(audio.dataset.playCount) + 1));
        });
        await desktop.getByRole("button", { name: "Drop" }).click();
        await desktop.waitForFunction(() => document.querySelector("audio").dataset.playCount === "1");
        await desktop.keyboard.press("m");
        await desktop.waitForFunction(() => document.querySelector("audio").muted);
        await desktop.getByRole("button", { name: "Drop" }).click();
        assert.equal(await desktop.locator("audio").getAttribute("data-play-count"), "1");
        const beforeRestart = await snapshot();
        await desktop.keyboard.press("r");
        await desktop.waitForFunction(before => document.querySelector("#game").toDataURL() !== before, beforeRestart);
        assert.equal(await desktop.locator("#lines").textContent(), "0");
        console.log("PASS desktop: WASM renders, keyboard controls, pause/resume, drop sound, mute, restart");

        const mobile = await browser.newPage({
            viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true,
        });
        monitor(mobile);
        await mobile.goto(url);
        await mobile.waitForFunction(() => /^[IOTSZJL]$/.test(document.querySelector("#next").textContent));
        const canvasBefore = await mobile.locator("#game").evaluate(canvas => canvas.toDataURL());
        await mobile.getByRole("button", { name: "Left" }).tap();
        await mobile.waitForFunction(before => document.querySelector("#game").toDataURL() !== before, canvasBefore);
        const control = await mobile.getByRole("button", { name: "Drop" }).boundingBox();
        assert(control && control.y + control.height <= 844 && control.x + control.width <= 390);
        await mobile.getByRole("button", { name: "Pause" }).tap();
        await mobile.getByRole("button", { name: "Resume" }).waitFor();
        console.log("PASS mobile: layout fits and responds to touch controls");
        assert.deepEqual(errors, [], "Browser errors");
    } finally {
        await browser.close();
    }
}

async function preview() {
    const root = process.argv[2] || resolve(__dirname, "../../dist");
    const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".wav": "audio/wav" };
    const server = createServer(async (req, res) => {
        const requestPath = new URL(req.url, "http://localhost").pathname;
        const match = /^\/falling-blocks\/([a-zA-Z0-9._-]*)$/.exec(requestPath);
        const filename = match?.[1] || "index.html";
        const type = types[extname(filename)];
        if (match && type) {
            try {
                const bytes = await readFile(join(root, filename));
                res.writeHead(200, { "Content-Type": type }).end(bytes);
                return;
            } catch {}
        }
        res.writeHead(404).end();
    });
    await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
    try {
        await play(`http://127.0.0.1:${server.address().port}/falling-blocks/`);
    } finally {
        server.close();
    }
}

preview().catch(error => {
    console.error(error);
    process.exitCode = 1;
});
