mod rename_without_password_tests {
    use crate::*;

    #[test]
    fn should_refuse_when_a_user_renames_themselves_without_a_password() {
        assert!(check_rename_without_password(2, false, 2).is_err());
    }

    #[test]
    fn should_refuse_when_an_administrator_renames_themselves_without_a_password() {
        assert!(check_rename_without_password(1, true, 1).is_err());
    }

    #[test]
    fn should_allow_when_an_administrator_renames_another_user() {
        assert!(check_rename_without_password(1, true, 2).is_ok());
    }

    #[test]
    fn should_refuse_when_a_general_user_renames_another_user() {
        assert!(check_rename_without_password(2, false, 3).is_err());
    }
}

mod settings_validation_tests {
    use crate::*;

    #[test]
    fn normalize_language_accepts_names_and_codes() {
        assert_eq!(normalize_language("en").unwrap(), LANG_ENGLISH);
        assert_eq!(normalize_language("English").unwrap(), LANG_ENGLISH);
        assert_eq!(normalize_language("ja").unwrap(), LANG_JAPANESE);
        assert_eq!(normalize_language("日本語").unwrap(), LANG_JAPANESE);
        assert_eq!(normalize_language("Japanese").unwrap(), LANG_JAPANESE);
    }

    #[test]
    fn normalize_language_rejects_unknown_values() {
        assert!(normalize_language("fr").is_err());
        assert!(normalize_language("").is_err());
    }

    #[test]
    fn normalize_font_size_accepts_keywords_and_percentages() {
        assert_eq!(normalize_font_size(FONT_SIZE_SMALL).unwrap(), FONT_SIZE_SMALL);
        assert_eq!(normalize_font_size(FONT_SIZE_MEDIUM).unwrap(), FONT_SIZE_MEDIUM);
        assert_eq!(normalize_font_size(FONT_SIZE_LARGE).unwrap(), FONT_SIZE_LARGE);
        assert_eq!(normalize_font_size("50").unwrap(), "50");
        assert_eq!(normalize_font_size("200").unwrap(), "200");
    }

    #[test]
    fn normalize_font_size_rejects_out_of_range_and_garbage() {
        assert!(normalize_font_size("49").is_err());
        assert!(normalize_font_size("201").is_err());
        assert!(normalize_font_size("huge").is_err());
        assert!(normalize_font_size("").is_err());
    }

    // Regression pins for PR6 / Fable-5 #22. `monthly_bounds_with_shift_for`
    // used to hand an unvalidated `month` down to
    // `services::period::monthly_period_bounds`, whose `.expect("end_of_month:
    // year/month must be valid")` panicked the backend thread on `month == 13`.
    // A dummy in-memory pool is enough because the guard short-circuits before
    // any query runs.
    #[tokio::test]
    async fn monthly_bounds_with_shift_rejects_out_of_range_month() {
        let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
        for bad_month in [0u32, 13, 100] {
            let result = monthly_bounds_with_shift_for(
                &pool,
                /*user_id*/ 1,
                2026,
                bad_month,
                /*start_day*/ 1,
                services::holiday::HolidayShift::None,
            )
            .await;
            assert!(
                result.is_err(),
                "month={} must be rejected before period::end_of_month runs",
                bad_month
            );
            let msg = result.unwrap_err();
            assert!(
                msg.contains(&bad_month.to_string()),
                "error must name the offending month: {}",
                msg
            );
        }
    }

    #[tokio::test]
    async fn monthly_bounds_with_shift_accepts_boundary_months() {
        let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
        for good_month in [1u32, 12] {
            let result = monthly_bounds_with_shift_for(
                &pool,
                1,
                2026,
                good_month,
                1,
                services::holiday::HolidayShift::None,
            )
            .await;
            assert!(
                result.is_ok(),
                "month={} boundary must still be accepted: {:?}",
                good_month,
                result.err()
            );
        }
    }
}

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

mod window_state_tests {
    use crate::keep_user_window_state;

    // The window fit runs on every page load. It used to unmaximize the
    // window first, so a maximized window dropped back to its default size
    // on every screen change.
    #[test]
    fn should_leave_the_window_alone_when_it_is_maximized_or_fullscreen() {
        assert!(keep_user_window_state(true, false));
        assert!(keep_user_window_state(false, true));
        assert!(keep_user_window_state(true, true));
    }

    #[test]
    fn should_fit_the_window_when_it_is_neither_maximized_nor_fullscreen() {
        assert!(!keep_user_window_state(false, false));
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
