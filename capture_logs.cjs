const { chromium } = require('playwright-core');
const { spawn } = require('child_process');
const path = require('path');

async function main() {
    console.log("Starting Tauri app...");
    const env = Object.assign({}, process.env, {
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=9222"
    });

    const tauriProcess = spawn('npm', ['run', 'dev'], {
        cwd: 'c:\\projects\\pet',
        env: env,
        shell: true
    });

    tauriProcess.stdout.on('data', data => console.log(`[Tauri] ${data}`));
    tauriProcess.stderr.on('data', data => console.error(`[Tauri ERR] ${data}`));

    console.log("Waiting for Tauri to initialize...");
    await new Promise(resolve => setTimeout(resolve, 15000));

    try {
        console.log("Connecting via CDP on port 9222...");
        const browser = await chromium.connectOverCDP('http://localhost:9222');
        const contexts = browser.contexts();
        if (contexts.length === 0) {
            console.log("No browser contexts found.");
            process.exit(1);
        }
        
        const page = contexts[0].pages()[0];
        console.log("Connected to Tauri WebView. Listening to console...");
        
        page.on('console', msg => {
            console.log(`[DEVTOOLS] ${msg.type().toUpperCase()}: ${msg.text()}`);
        });
        
        console.log("Triggering move_window_relative directly...");
        await page.evaluate(async () => {
            try {
                await window.__TAURI__.core.invoke('move_window_relative', { dx: 10, dy: 0 });
                console.log("CDP TEST: move_window_relative Succeeded!");
            } catch (err) {
                console.error("CDP TEST ERROR: " + err);
            }
        });

        // Wait a bit to capture logs
        await new Promise(resolve => setTimeout(resolve, 5000));
        
        await browser.close();
    } catch (err) {
        console.error("CDP Error:", err);
    } finally {
        tauriProcess.kill();
        process.exit(0);
    }
}

main();
