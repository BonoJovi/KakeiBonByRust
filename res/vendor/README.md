# res/vendor

Third-party code and shims that the HTML import maps load from the app itself.
Nothing here is fetched from the network at runtime, so the app works offline
and stays inside the CSP (`script-src 'self'`).

アプリ実行時にネットワークから取得しないよう、外部ライブラリとシムをここに同梱しています。

| Import specifier | File | Source |
|---|---|---|
| `@tauri-apps/api/core` | `tauri-api-core.js` | Shim over `window.__TAURI__.core` (`app.withGlobalTauri: true` in `tauri.conf.json`); the version follows the `tauri` crate |
| `chart.js` | `chartjs-auto.js` → `chart.umd.min.js` | chart.js **4.6.2**, `dist/chart.umd.min.js` from the npm tarball, unmodified (MIT, see `chart.js.LICENSE.md`) |

## chart.js checksums

- npm tarball integrity: `sha512-xachB+pPHjp0syJi7llUBA1w3kMYl6NF3o7eVrvjnWCT+IB2zMaF2pX5UYDiwbbfsioFEIRnAjreNOMsGj5TIA==`
- `chart.umd.min.js` SHA-256: `3f288f4f26882c26b58931fb586a9b4f30370b5de38d69dc005b0bd05b08e113`

## Updating chart.js

```bash
npm pack chart.js@<version>        # npm checks the tarball against the registry integrity
tar -xzf chart.js-<version>.tgz
cp package/dist/chart.umd.min.js res/vendor/chart.umd.min.js
cp package/LICENSE.md res/vendor/chart.js.LICENSE.md
sha256sum res/vendor/chart.umd.min.js
```

Then update the version and checksums above, and check the dashboard charts
in a release build (`cargo tauri build`), because `cargo tauri dev` does not
apply the CSP.
