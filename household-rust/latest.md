# household-rust: failure

- commit: 80f9f47eb4c4c1ac81ac1eb096b073a7b41bd733
- ref: rust
- run: https://github.com/plentysoftware/plenty-calendar/actions/runs/49695057862
- time: 2026-12-16T01:47:24Z

## Errors
```
error: could not compile `plenty-calendar` (lib) due to 1 previous error
warning: unused dependency `plenty-web`
  --> Cargo.toml:26:1
   |
26 | plenty-web = { path = "../../plenty-core/crates/plenty-web" }
```
## End of the log
```
   Compiling lyon_extra v1.1.0
   Compiling rustls-webpki v0.103.17
   Compiling itertools v0.15.0
   Compiling glutin v0.32.3
   Compiling iana-time-zone v0.1.65
   Compiling strum v0.28.0
   Compiling http v1.6.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/_temp/slint/helper_crates/vtable/macro)
   Compiling pin-project-internal v1.2.0
   Compiling ndk-context v0.1.1
   Compiling smol_str v0.3.7
   Compiling foldhash v0.1.5
   Compiling by_address v1.2.1
   Compiling typed-index-collections v3.5.0
   Compiling android-properties v0.2.2
   Compiling allocator-api2 v0.2.22
   Compiling hashbrown v0.16.1
   Compiling hashbrown v0.15.5
   Compiling pin-project v1.2.0
   Compiling vtable v0.5.2 (/home/runner/work/_temp/slint/helper_crates/vtable)
   Compiling ureq-proto v0.7.2
   Compiling chrono v0.4.46
   Compiling string_cache v0.11.0
   Compiling parley v0.13.0
   Compiling lyon_algorithms v1.0.22
   Compiling webpki-roots v1.0.12
   Compiling taffy v0.15.1
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/_temp/slint/internal/renderers/skia)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/_temp/slint/internal/core-macros)
   Compiling constant_time_eq v0.6.2
   Compiling sys-locale v0.3.2
   Compiling utf8-zero v0.8.1
   Compiling extended v0.1.0
   Compiling dtoa v1.0.11
   Compiling slab v0.4.12
   Compiling pin-weak v1.1.0
   Compiling android-build v0.1.4
   Compiling getrandom v0.4.4
   Compiling ryu v1.0.23
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling pdf-writer v0.16.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/_temp/slint/internal/core)
   Compiling dtoa-short v0.3.5
   Compiling ureq v3.6.0
   Compiling symphonia-format-riff v0.6.1
   Compiling skia-safe v0.157.0
   Compiling hashlink v0.10.0
   Compiling clru v0.6.3
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling accesskit_consumer v0.39.3
   Compiling tendril v0.5.1
   Compiling plenty-protocol v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-protocol)
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling cssparser-macros v0.7.1
   Compiling glow v0.18.0
   Compiling fallible-iterator v0.3.0
   Compiling fallible-streaming-iterator v0.1.9
   Compiling rusqlite v0.37.0
   Compiling cssparser v0.38.0
   Compiling symphonia v0.6.1
   Compiling plenty-sync v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-sync)
   Compiling markup5ever v0.40.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling md-5 v0.10.6
   Compiling servo_arc v0.5.0
   Compiling jiff-core v0.1.8
   Compiling jiff-tzdb v0.1.10
   Compiling typed-path v0.13.0
   Compiling qrcode v0.15.0
   Compiling plenty-ui v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui)
   Compiling zip v9.9.0
   Compiling jiff v0.2.46
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling selectors v0.41.0
   Compiling plenty-audio v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-audio)
   Compiling html5ever v0.40.1
   Compiling plenty-store v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/_temp/slint/api/rs/build)
   Compiling ego-tree v0.11.1
   Compiling holidays-rs v0.8.1
   Compiling calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/calendar)
   Compiling scraper v0.29.0
   Compiling plenty-calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/app)
   Compiling plenty-shell v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-shell)
   Compiling plenty-backup v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-backup)
   Compiling slint-macros v1.20.0 (/home/runner/work/_temp/slint/api/rs/macros)
   Compiling calendar-logic v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/logic)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling plenty-web v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-web)
error[E0599]: no method named `as_weak` found for reference `&slint_generatedCalendarWindow::CalendarWindow` in the current scope
   --> src/extras.rs:252:20
    |
252 |     let weak = win.as_weak();
    |                    ^^^^^^^ method not found in `&slint_generatedCalendarWindow::CalendarWindow`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ComponentHandle` which provides `as_weak` is implemented but not in scope; perhaps you want to import it
    |
  6 + use slint::ComponentHandle;
    |

For more information about this error, try `rustc --explain E0599`.
error: could not compile `plenty-calendar` (lib) due to 1 previous error
warning: unused dependency `plenty-web`
  --> Cargo.toml:26:1
   |
26 | plenty-web = { path = "../../plenty-core/crates/plenty-web" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `plenty-web`
warning: `plenty-calendar` (manifest) generated 1 warning
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
