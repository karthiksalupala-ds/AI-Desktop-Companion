const { spawn } = require('child_process');
const fs = require('fs');
const http = require('http');

async function runTest() {
    console.log("Starting backend...");
    const backend = spawn('cargo', ['run'], { cwd: 'c:\\projects\\pet\\src-tauri' });
    
    let output = "";
    backend.stdout.on('data', data => { output += data.toString(); console.log("[Backend]", data.toString().trim()); });
    backend.stderr.on('data', data => { output += data.toString(); console.log("[Backend Err]", data.toString().trim()); });

    await new Promise(r => setTimeout(r, 10000)); // wait for startup

    console.log("\n--- TEST 1: Pacing ---");
    for (let i = 0; i < 6; i++) {
        fs.writeFileSync('c:\\projects\\pet\\test_dummy.txt', 'test ' + i);
        await new Promise(r => setTimeout(r, 500));
    }
    
    await new Promise(r => setTimeout(r, 5000));
    const pacePassed = output.includes("Behavior: \"Pace\"");
    console.log(`Pacing Pass: ${pacePassed}`);

    console.log("\n--- TEST 2: Celebration ---");
    // Since we don't have ws installed by default, we can trigger build success via TerminalObserver by creating a dummy folder?
    // Wait, the ide server handles terminal_session! We need ws.
    
    backend.kill();
    process.exit(0);
}

runTest();
