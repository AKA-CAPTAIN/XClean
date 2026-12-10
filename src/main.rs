#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::WebviewUrl;

fn is_allowed_host(host: &str) -> bool {
    host == "x.com"
        || host.ends_with(".x.com")
        || host == "twitter.com"
        || host.ends_with(".twitter.com")
        || host == "twimg.com"
        || host.ends_with(".twimg.com")
        || host == "t.co"
        || host.ends_with(".t.co")
        || host == "pscp.tv"
        || host.ends_with(".pscp.tv")
        || host == "periscope.tv"
        || host.ends_with(".periscope.tv")
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url = "https://x.com/"
                .parse::<tauri::Url>()
                .expect("invalid X URL");

            let privacy_script = r#"
(() => {
  const style = document.createElement('style');
  style.textContent = '[data-testid="placementTracking"] article,[data-testid="promotedTweet"],[data-testid="advertisement"],[aria-label*="Promoted"],[aria-label*="Sponsored"]{display:none!important}';
  (document.head || document.documentElement).appendChild(style);
})();
"#;

            let _window = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(url),
            )
            .title("XClean")
            .inner_size(1280.0, 800.0)
            .min_inner_size(800.0, 500.0)
            .resizable(true)
            .decorations(true)
            .visible(true)
            .additional_browser_args("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,OptimizationHints,MediaRouter,Translate --autoplay-policy=no-user-gesture-required --disable-background-networking --disable-component-update --disable-domain-reliability --disk-cache-size=33554432 --media-cache-size=16777216 --js-flags=--max-old-space-size=256")
            .initialization_script(privacy_script)
            .on_navigation(|url| {
                url.scheme() == "https"
                    && url
                        .host_str()
                        .map(is_allowed_host)
                        .unwrap_or(false)
            })
            .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running XClean");
}
