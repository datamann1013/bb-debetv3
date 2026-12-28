// Source of truth: v3/docs/testsuite.md > E2E-tester (browser)
//
// Uses headless_chrome to drive a real Chromium browser.
// Chromium must be installed: npx playwright install chromium
//
// The server runs in a separate OS thread so browser blocking calls
// don't starve the async runtime.

use bbdebet3::http;
use bbdebet3::http::state::AppState;
use bbdebet3::kernel::Kernel;
use headless_chrome::{Browser, LaunchOptions};
use std::sync::Mutex;

/// Serialize browser tests — parallel Chromium instances are flaky.
static BROWSER_LOCK: Mutex<()> = Mutex::new(());

/// Start the axum server on a random port in a background thread.
/// Returns the base URL. Server runs until the process exits.
fn start_server() -> String {
    let (tx, rx) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();

            let state = AppState::new(Kernel::new_with_test_data());
            let app = http::app_with_state(state);

            tx.send(format!("http://127.0.0.1:{port}")).unwrap();
            axum::serve(listener, app).await.unwrap();
        });
    });

    rx.recv().unwrap()
}

fn launch_browser() -> Browser {
    // shortcut: no auto-discovery of every Chrome flavor — playwright cache or CHROME_PATH
    let path: Option<std::path::PathBuf> = std::env::var("CHROME_PATH").ok().map(Into::into).or_else(|| {
        let home = std::env::var("HOME").ok()?;
        let cache = std::path::PathBuf::from(home).join(".cache/ms-playwright");
        let mut entries: Vec<_> = std::fs::read_dir(&cache)
            .ok()?
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with("chromium-"))
            .map(|e| e.path())
            .collect();
        entries.sort();
        entries.pop().map(|d| d.join("chrome-linux64/chrome")).filter(|p| p.exists())
    });
    Browser::new(LaunchOptions { headless: true, path, ..Default::default() })
        .expect("Failed to launch browser — is Chromium installed?")
}

/// Wait for a condition to be true, polling every 100ms, up to 15 seconds.
/// (Generous: parallel test runs load 3 Chromium instances at once.)
fn wait_for<F: Fn() -> bool>(f: F, msg: &str) {
    for _ in 0..150 {
        if f() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("timeout waiting for: {msg}");
}

/// Get page text (innerText) for assertions.
fn page_text(tab: &headless_chrome::Tab) -> String {
    tab.get_content().unwrap_or_default()
}

/// E2E: login by typing username, purchase a product, verify saldo updates.
/// Covers pain points #1 (menu popup) and #2 (popups unreliable).
#[test]
fn e2e_login_autocomplete_and_buy() {
    let _guard = BROWSER_LOCK.lock().unwrap();
    let base_url = start_server();
    let browser = launch_browser();

    let tab = browser.new_tab().unwrap();
    tab.navigate_to(&format!("{base_url}/")).unwrap();

    // 1. Verify login page loaded — text input visible.
    wait_for(|| tab.find_element("input[name='username']").is_ok(), "login input");
    let input = tab.find_element("input[name='username']").unwrap();

    // 2. Type username (typing, not selecting from dropdown).
    input.click().unwrap();
    input.type_into("ola").unwrap();

    // 3. Submit the form.
    tab.find_element("button[type='submit']").unwrap().click().unwrap();

    // 4. Verify purchase screen loaded.
    wait_for(|| page_text(&tab).contains("Cola"), "purchase page with products");
    let text = page_text(&tab);
    assert!(text.contains("Cola"), "should show Cola");
    assert!(text.contains("Snickers"), "should show Snickers");
    assert!(text.contains("ola"), "should show logged-in user");

    // 5. Verify 0-count product shown as disabled "tom" button.
    assert!(text.contains("Fanta"), "Fanta should be visible");
    assert!(text.contains("tom"), "should show 'tom' for 0-count");

    // 6. Click Cola to add to cart.
    tab.find_element("form[action='/cart/add'] button").unwrap().click().unwrap();
    wait_for(|| page_text(&tab).contains("Handlekurv"), "cart to update");

    // 7. Confirm purchase.
    tab.find_element("form[action='/purchase/confirm'] button").unwrap().click().unwrap();
    wait_for(
        || page_text(&tab).contains("Kjøpt") || page_text(&tab).contains("-15,00 kr"),
        "purchase confirmation or balance update",
    );

    // 8. Verify balance updated.
    let text = page_text(&tab);
    assert!(
        text.contains("-15,00 kr") || text.contains("Kjøpt"),
        "should show updated balance or purchase confirmation"
    );
}

/// E2E: admin storage page shows all products including 0-count.
/// Covers pain point #6 — 0-count products must appear.
#[test]
fn e2e_admin_storage_shows_zero_count() {
    let _guard = BROWSER_LOCK.lock().unwrap();
    let base_url = start_server();
    let browser = launch_browser();

    let tab = browser.new_tab().unwrap();
    tab.navigate_to(&format!("{base_url}/admin")).unwrap();

    wait_for(|| tab.find_element("input[name='password']").is_ok(), "admin login input");
    let input = tab.find_element("input[name='password']").unwrap();
    input.click().unwrap();
    input.type_into("admin").unwrap();
    tab.find_element("button[type='submit']").unwrap().click().unwrap();

    wait_for(|| page_text(&tab).contains("Lager"), "admin storage page");
    let text = page_text(&tab);
    assert!(text.contains("Cola"), "should show Cola");
    assert!(text.contains("Fanta"), "should show Fanta (0-count)");
    assert!(text.contains("Tom"), "should show 'Tom' for 0-count product");
}

/// E2E: glass user login — anonymous cash mode.
#[test]
fn e2e_glass_user_login() {
    let _guard = BROWSER_LOCK.lock().unwrap();
    let base_url = start_server();
    let browser = launch_browser();

    let tab = browser.new_tab().unwrap();
    tab.navigate_to(&format!("{base_url}/")).unwrap();

    wait_for(|| tab.find_element("input[name='username']").is_ok(), "login input");
    let input = tab.find_element("input[name='username']").unwrap();
    input.click().unwrap();
    input.type_into("glass").unwrap();
    tab.find_element("button[type='submit']").unwrap().click().unwrap();

    wait_for(|| page_text(&tab).contains("Glass"), "glass user purchase page");
    assert!(page_text(&tab).contains("Glass"), "should show Glass user");
}
