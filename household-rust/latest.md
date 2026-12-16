# household-rust: failure

- commit: cd61e46b663a5c723ae026115b24fe4058265232
- ref: rust
- run: https://github.com/plentysoftware/plenty-calendar/actions/runs/49685519868
- time: 2026-12-16T00:44:49Z

## Errors
```
error: could not compile `plenty-calendar` (lib) due to 1 previous error; 1 warning emitted
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/_temp/slint/internal/renderers/skia)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/_temp/slint/internal/core-macros)
   Compiling constant_time_eq v0.6.2
   Compiling sys-locale v0.3.2
   Compiling slab v0.4.12
   Compiling getrandom v0.4.4
   Compiling pin-weak v1.1.0
   Compiling android-build v0.1.4
   Compiling extended v0.1.0
   Compiling utf8-zero v0.8.1
   Compiling ryu v1.0.23
   Compiling dtoa v1.0.11
   Compiling i-slint-core v1.20.0 (/home/runner/work/_temp/slint/internal/core)
   Compiling dtoa-short v0.3.5
   Compiling pdf-writer v0.16.0
   Compiling ureq v3.6.0
   Compiling symphonia-format-riff v0.6.1
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling skia-safe v0.157.0
   Compiling clru v0.6.3
   Compiling hashlink v0.10.0
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling accesskit_consumer v0.39.3
   Compiling tendril v0.5.1
   Compiling plenty-protocol v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-protocol)
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling cssparser-macros v0.7.1
   Compiling glow v0.18.0
   Compiling fallible-iterator v0.3.0
   Compiling fallible-streaming-iterator v0.1.9
   Compiling rusqlite v0.37.0
   Compiling cssparser v0.38.0
   Compiling symphonia v0.6.1
   Compiling plenty-sync v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-sync)
   Compiling markup5ever v0.40.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling md-5 v0.10.6
   Compiling servo_arc v0.5.0
   Compiling typed-path v0.13.0
   Compiling qrcode v0.15.0
   Compiling jiff-tzdb v0.1.10
   Compiling jiff-core v0.1.8
   Compiling jiff v0.2.46
   Compiling zip v9.9.0
   Compiling plenty-ui v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui)
   Compiling selectors v0.41.0
   Compiling plenty-audio v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-audio)
   Compiling html5ever v0.40.1
   Compiling plenty-store v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/_temp/slint/api/rs/build)
   Compiling ego-tree v0.11.1
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling holidays-rs v0.8.1
   Compiling scraper v0.29.0
   Compiling plenty-calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/app)
   Compiling calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/calendar)
   Compiling plenty-shell v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-shell)
   Compiling plenty-backup v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-backup)
   Compiling slint-macros v1.20.0 (/home/runner/work/_temp/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling calendar-logic v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/logic)
   Compiling plenty-web v0.22.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-web)
warning: plenty-calendar@0.21.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-calendar@0.21.0:    --> /home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui/ui/calendar.slint:256:13
warning: plenty-calendar@0.21.0:     |
warning: plenty-calendar@0.21.0: 256 |             viewport-height: 24 * root.hour-height;
warning: plenty-calendar@0.21.0:     |             ^^^^^^^^^^^^^^^
warning: plenty-calendar@0.21.0:     |
warning: plenty-calendar@0.21.0: The property 'viewport-y' has been deprecated: Please use 'content-y' instead
warning: plenty-calendar@0.21.0:    --> /home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui/ui/calendar.slint:257:13
warning: plenty-calendar@0.21.0:     |
warning: plenty-calendar@0.21.0: 257 |             viewport-y: -root.start-hour * root.hour-height;
warning: plenty-calendar@0.21.0:     |             ^^^^^^^^^^
error[E0599]: no method named `id` found for struct `PhoneZone<'a>` in the current scope
  --> src/android.rs:79:52
   |
79 |         plenty_shell::zone::PhoneZone::new(self.0).id()
   |                                                    ^^ method not found in `PhoneZone<'_>`
   |
  ::: /home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-sync/src/calendar_bridge.rs:22:8
   |
22 |     fn id(&self) -> String;
   |        -- the method is available for `PhoneZone<'_>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Zone` which provides `id` is implemented but not in scope; perhaps you want to import it
   |
 5 + use plenty_sync::calendar_bridge::Zone;
   |

warning: unused variable: `phone`
   --> src/lib.rs:312:19
    |
312 |     fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
    |                   ^^^^^ help: if this is intentional, prefix it with an underscore: `_phone`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

For more information about this error, try `rustc --explain E0599`.
warning: `plenty-calendar` (lib) generated 1 warning
warning: plenty-calendar@0.21.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-calendar@0.21.0:    --> /home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui/ui/calendar.slint:256:13
warning: plenty-calendar@0.21.0:     |
warning: plenty-calendar@0.21.0: 256 |             viewport-height: 24 * root.hour-height;
warning: plenty-calendar@0.21.0:     |             ^^^^^^^^^^^^^^^
warning: plenty-calendar@0.21.0:     |
warning: plenty-calendar@0.21.0: The property 'viewport-y' has been deprecated: Please use 'content-y' instead
warning: plenty-calendar@0.21.0:    --> /home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui/ui/calendar.slint:257:13
warning: plenty-calendar@0.21.0:     |
warning: plenty-calendar@0.21.0: 257 |             viewport-y: -root.start-hour * root.hour-height;
warning: plenty-calendar@0.21.0:     |             ^^^^^^^^^^
error: could not compile `plenty-calendar` (lib) due to 1 previous error; 1 warning emitted
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
