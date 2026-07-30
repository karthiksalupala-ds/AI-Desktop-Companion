const dgram = require('dgram');
const { WebSocketServer } = require('ws');

const UDP_PORT = 4823;
const WS_PORT = 4822;

const udpServer = dgram.createSocket('udp4');
const wss = new WebSocketServer({ port: WS_PORT, path: '/adk' });

console.log(`[ADK Server] Starting...`);

let clients = [];

wss.on('connection', (ws) => {
    console.log('[ADK Server] Dashboard connected');
    clients.push(ws);
    
    ws.on('close', () => {
        console.log('[ADK Server] Dashboard disconnected');
        clients = clients.filter(c => c !== ws);
    });
});

udpServer.on('message', (msg, rinfo) => {
    // Broadcast to all connected WebSockets
    const msgStr = msg.toString('utf-8');
    for (const ws of clients) {
        if (ws.readyState === 1) { // OPEN
            ws.send(msgStr);
        }
    }
});

udpServer.on('error', (err) => {
    console.error(`[ADK Server] UDP server error:\n${err.stack}`);
    udpServer.close();
});

udpServer.bind(UDP_PORT, () => {
    console.log(`[ADK Server] UDP listener bound on port ${UDP_PORT}`);
});

console.log(`[ADK Server] WebSocket server listening on ws://localhost:${WS_PORT}/adk`);
