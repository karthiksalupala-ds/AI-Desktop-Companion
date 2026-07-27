import * as vscode from 'vscode';
import { IdeWebsocketClient } from './ws';

let wsClient: IdeWebsocketClient | undefined;

export function activate(context: vscode.ExtensionContext) {
    console.log('Desktop AI Pet extension is now active!');

    wsClient = new IdeWebsocketClient();

    let connectCmd = vscode.commands.registerCommand('desktop-ai-pet.connect', () => {
        wsClient?.connect();
        vscode.window.showInformationMessage('Reconnecting to Desktop AI Pet...');
    });
    context.subscriptions.push(connectCmd);

    // Track active file
    context.subscriptions.push(
        vscode.window.onDidChangeActiveTextEditor(editor => {
            if (editor) {
                wsClient?.sendEvent({
                    type: "active_file",
                    file: editor.document.fileName
                });
            }
        })
    );

    // Track cursor (debounced)
    let cursorTimeout: NodeJS.Timeout | undefined;
    context.subscriptions.push(
        vscode.window.onDidChangeTextEditorSelection(e => {
            if (cursorTimeout) {
                clearTimeout(cursorTimeout);
            }
            cursorTimeout = setTimeout(() => {
                if (e.selections.length > 0) {
                    wsClient?.sendEvent({
                        type: "cursor",
                        file: e.textEditor.document.fileName,
                        line: e.selections[0].active.line + 1
                    });
                }
            }, 500); // 500ms debounce
        })
    );

    // Track file save
    context.subscriptions.push(
        vscode.workspace.onDidSaveTextDocument(document => {
            wsClient?.sendEvent({
                type: "save",
                file: document.fileName
            });
        })
    );

    // Track diagnostics (errors/warnings)
    context.subscriptions.push(
        vscode.languages.onDidChangeDiagnostics(e => {
            for (const uri of e.uris) {
                const diagnostics = vscode.languages.getDiagnostics(uri);
                for (const d of diagnostics) {
                    wsClient?.sendEvent({
                        type: "diagnostic",
                        file: uri.fsPath,
                        line: d.range.start.line + 1,
                        severity: d.severity === vscode.DiagnosticSeverity.Error ? "error" : "warning",
                        message: d.message
                    });
                }
            }
        })
    );

    // Track terminal output (heuristics for build)
    let activeCommand = "";
    if ((vscode.window as any).onDidWriteTerminalData) {
        context.subscriptions.push(
            (vscode.window as any).onDidWriteTerminalData((e: any) => {
                const data = e.data.toString();
                
                // Simple heuristic to catch cargo build / npm run
            if (data.includes("cargo build") || data.includes("cargo run") || data.includes("npm run")) {
                activeCommand = data.trim();
                wsClient?.sendEvent({
                    type: "terminal",
                    command: activeCommand
                });
            }

            // Heuristic for exit code
            if (data.includes("Finished") || data.includes("compiled successfully")) {
                wsClient?.sendEvent({
                    type: "build",
                    command: activeCommand,
                    exit_code: 0
                });
            } else if (data.includes("error: could not compile") || data.includes("ERR!")) {
                wsClient?.sendEvent({
                    type: "build",
                    command: activeCommand,
                    exit_code: 1
                });
            }
        })
        );
    }
}

export function deactivate() {
    wsClient?.disconnect();
}
