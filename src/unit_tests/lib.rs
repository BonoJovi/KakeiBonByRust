mod csp_tests {
    // latent-audit L32: the CSP allowed every inline script ('unsafe-inline')
    // only because of the importmap in each page. Tauri adds a sha256 hash of
    // each inline <script> (importmap included) to script-src when it embeds
    // the pages, so the importmap runs without it.

    fn script_src() -> String {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../../tauri.conf.json"))
            .expect("tauri.conf.json should be valid JSON");
        let csp = conf["app"]["security"]["csp"]
            .as_str()
            .expect("app.security.csp should be a string");
        csp.split(';')
            .map(str::trim)
            .find(|d| d.starts_with("script-src "))
            .expect("the CSP should have a script-src directive")
            .to_string()
    }

    #[test]
    fn should_not_allow_every_inline_script_when_the_csp_is_read() {
        let directive = script_src();
        assert!(
            !directive.contains("'unsafe-inline'"),
            "script-src must not contain 'unsafe-inline': {directive}"
        );
        assert!(directive.contains("'self'"), "script-src must keep 'self': {directive}");
    }

    // Tauri hashes <script> elements only. An inline event handler attribute
    // (onclick="...") would be blocked once 'unsafe-inline' is gone.
    #[test]
    fn should_have_no_inline_event_handler_when_the_pages_are_read() {
        let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&res).expect("res/ should be readable") {
            let path = entry.expect("res/ entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("html") {
                continue;
            }
            let html = std::fs::read_to_string(&path).expect("page should be readable");
            found.extend(
                inline_event_handlers(&html)
                    .into_iter()
                    .map(|h| format!("{}: {}", path.display(), h)),
            );
        }
        assert!(found.is_empty(), "inline event handlers: {found:?}");
    }

    /// `on<name>=` attributes in `html`. An attribute may follow any ASCII
    /// whitespace (space, tab, newline), not only a space.
    fn inline_event_handlers(html: &str) -> Vec<String> {
        let lower = html.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        let mut found = Vec::new();
        for (pos, _) in lower.match_indices("on") {
            if pos == 0 || !bytes[pos - 1].is_ascii_whitespace() {
                continue;
            }
            let rest = &lower[pos + 2..];
            let name_len = rest.bytes().take_while(u8::is_ascii_lowercase).count();
            if name_len > 0 && rest[name_len..].trim_start().starts_with('=') {
                found.push(lower[pos..pos + 2 + name_len].to_string());
            }
        }
        found
    }

    #[test]
    fn should_find_an_inline_event_handler_when_any_whitespace_comes_before_it() {
        assert_eq!(inline_event_handlers(r#"<button onclick="save()">"#), ["onclick"]);
        assert_eq!(inline_event_handlers("<button\nonclick=\"save()\">"), ["onclick"]);
        assert_eq!(inline_event_handlers("<body\tONLOAD = \"init()\">"), ["onload"]);
        assert!(inline_event_handlers(r#"<p class="icon">Phone on desk</p>"#).is_empty());
    }
}


mod capability_tests {
    // Devin security review #1: `core:default` let the webview call the
    // core window / tray / image / menu / path / event APIs, which the app
    // does not use. Injected script could, for example, write a tray icon
    // PNG into any folder. The pages only call the app's own commands,
    // which need no capability, so the main window gets no permissions.

    fn capability() -> serde_json::Value {
        serde_json::from_str(include_str!("../../capabilities/default.json"))
            .expect("capabilities/default.json should be valid JSON")
    }

    #[test]
    fn should_grant_no_core_permission_when_the_main_window_capability_is_read() {
        let cap = capability();
        let permissions = cap["permissions"]
            .as_array()
            .expect("permissions should be an array");
        assert!(
            permissions.is_empty(),
            "the main window needs no permissions; found {:?}",
            permissions
        );
        assert_eq!(cap["windows"], serde_json::json!(["main"]));
    }
}
