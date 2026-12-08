// Local stand-in for '@tauri-apps/api/core'.
//
// The HTML import maps point '@tauri-apps/api/core' here instead of a CDN, so
// the app needs no network access and passes the CSP (script-src 'self').
// The real implementation is the global API that Tauri injects into every
// page when `app.withGlobalTauri` is true in tauri.conf.json. That API ships
// inside the tauri crate, so its version always matches the Rust side.
//
// Jest maps the same specifier to res/tests/__mocks__/@tauri-apps/api/core.js,
// so tests do not load this file.

export function invoke(cmd, args, options) {
    const core = globalThis.__TAURI__?.core;
    if (!core) {
        return Promise.reject(new Error(
            'window.__TAURI__.core is missing: set app.withGlobalTauri to true in tauri.conf.json'
        ));
    }
    return core.invoke(cmd, args, options);
}
