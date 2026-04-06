import * as path from 'path';
import { ExtensionContext } from 'vscode';
import {
    LanguageClient,
    LanguageClientOptions,
    ServerOptions
} from 'vscode-languageclient/node';

let client: LanguageClient;

export function activate(context: ExtensionContext) {
    let serverExe = process.platform === 'win32' ? 'server.exe' : 'server';

    // The rust server is built into the target/debug directory of the server folder.
    let serverPath = context.asAbsolutePath(
        path.join('..', 'server', 'target', 'debug', serverExe)
    );

    let serverOptions: ServerOptions = {
        run: { command: serverPath },
        debug: { command: serverPath }
    };

    let clientOptions: LanguageClientOptions = {
        documentSelector: [{ scheme: 'file', language: 'rust' }]
    };

    client = new LanguageClient(
        'rustCppInterop',
        'Rust-C++ Interop Language Server',
        serverOptions,
        clientOptions
    );

    client.start();
}

export function deactivate(): Thenable<void> | undefined {
    if (!client) {
        return undefined;
    }
    return client.stop();
}
