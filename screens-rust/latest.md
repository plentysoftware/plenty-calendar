# screens-rust: failure

- commit: 80f9f47eb4c4c1ac81ac1eb096b073a7b41bd733
- ref: rust
- run: https://github.com/plentysoftware/plenty-calendar/actions/runs/49695058297
- time: 2026-12-16T01:44:39Z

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
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 652 packages to highest compatible versions
      Adding crypto-common v0.1.6 (available: v0.1.7)
      Adding icu_collections v2.3.0 (available: v2.4.0)
      Adding icu_decimal v2.3.0 (available: v2.4.0)
      Adding icu_decimal_data v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback_data v2.3.0 (available: v2.4.0)
      Adding icu_normalizer v2.3.0 (available: v2.4.0)
      Adding icu_normalizer_data v2.3.0 (available: v2.4.0)
      Adding icu_plurals v2.3.0 (available: v2.4.0)
      Adding icu_plurals_data v2.3.0 (available: v2.4.0)
      Adding icu_properties v2.3.0 (available: v2.4.0)
      Adding icu_properties_data v2.3.0 (available: v2.4.0)
      Adding icu_segmenter v2.3.0 (available: v2.4.0)
      Adding icu_segmenter_data v2.3.0 (available: v2.4.0)
      Adding jiff v0.2.46 (available: v1.1.1)
 Downloading crates ...
  Downloaded jobserver v0.1.36
   Compiling jobserver v0.1.36
   Compiling plenty-crypto v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-crypto)
   Compiling plenty-model v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-model)
   Compiling plenty-protocol v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-protocol)
   Compiling cc v1.14.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/vendor/accesskit_android-0.9.1)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-pdf v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-pdf)
   Compiling plenty-ui v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui)
   Compiling plenty-audio v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-audio)
   Compiling ring v0.17.14
   Compiling android-activity v0.6.1
   Compiling skia-bindings v0.157.0
   Compiling libsqlite3-sys v0.35.0
   Compiling skia-safe v0.157.0
   Compiling calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/calendar)
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/_temp/slint/internal/renderers/skia)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling plenty-calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/app)
   Compiling plenty-backup v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-backup)
   Compiling rustls v0.23.49
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling rustls-webpki v0.103.17
   Compiling ureq v3.6.0
   Compiling plenty-sync v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-sync)
   Compiling plenty-web v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-web)
   Compiling rusqlite v0.37.0
   Compiling plenty-store v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-store)
   Compiling plenty-shell v0.24.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-shell)
   Compiling calendar-logic v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/logic)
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
