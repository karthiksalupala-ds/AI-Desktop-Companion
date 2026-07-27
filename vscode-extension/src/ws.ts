import * as WebSocket from 'ws';

export interface IdeEvent {
    type: "active_file" | "cursor" | "diagnostic" | "save" | "terminal" | "build";
    file?: string;
    line?: number;
    content?: string;
    severity?: "error" | "warning";
    message?: string;
    command?: string;
    stdout?: string;
    stderr?: string;
    exit_code?: number;
}

export class IdeWebsocketClient {
    private ws: WebSocket | null = null;
    private reconnectTimer: NodeJS.Timeout | null = null;

    constructor() {
        this.connect();
    }

    public connect() {
        if (this.ws && (this.ws.readyState === WebSocket.OPEN || this.ws.readyState === WebSocket.CONNECTING)) {
            return;
        }

        try {
            this.ws = new WebSocket('ws://127.0.0.1:4821/ws');

            this.ws.on('open', () => {
                console.log('Connected to Desktop AI Pet');
            });

            this.ws.on('close', () => {
                console.log('Disconnected from Desktop AI Pet. Reconnecting in 5s...');
                this.scheduleReconnect();
            });

            this.ws.on('error', (err) => {
                console.error('WebSocket error:', err);
                // close event will fire, which handles reconnect
            });
        } catch (e) {
            this.scheduleReconnect();
        }
    }

    private scheduleReconnect() {
        if (this.reconnectTimer) {
            clearTimeout(this.reconnectTimer);
        }
        this.reconnectTimer = setTimeout(() => {
            this.connect();
        }, 5000);
    }

    public sendEvent(event: IdeEvent) {
        if (this.ws && this.ws.readyState === WebSocket.OPEN) {
            this.ws.send(JSON.stringify(event));
        }
    }

    public disconnect() {
        if (this.reconnectTimer) {
            clearTimeout(this.reconnectTimer);
        }
        if (this.ws) {
            this.ws.close();
            this.ws = null;
        }
    }
}
