# household-rust: failure

- commit: 19b6949d051cddf3a32870c345bb84e6217e3010
- ref: rust
- run: https://github.com/plentysoftware/plenty-calendar/actions/runs/49701621014
- time: 2026-12-16T02:34:06Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
A problem occurred configuring root project 'plenty-calendar'.
> Could not resolve all artifacts for configuration 'classpath'.
   > Could not resolve org.jetbrains.kotlin:kotlin-stdlib:2.4.10.
     Required by:
```
## End of the log
```
   Compiling aes-gcm v0.10.3
   Compiling ndk v0.9.0
   Compiling p256 v0.13.2
   Compiling url v2.5.9
   Compiling rayon v1.12.0
   Compiling lyon_extra v1.1.0
   Compiling itertools v0.15.0
   Compiling glutin v0.32.3
   Compiling iana-time-zone v0.1.65
   Compiling strum v0.28.0
   Compiling pbkdf2 v0.12.2
   Compiling sha1 v0.10.7
   Compiling pin-project-internal v1.2.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/_temp/slint/helper_crates/vtable/macro)
   Compiling rustls v0.23.49
   Compiling ndk-context v0.1.1
   Compiling by_address v1.2.1
   Compiling foldhash v0.1.5
   Compiling smol_str v0.3.7
   Compiling typed-index-collections v3.5.0
   Compiling allocator-api2 v0.2.22
   Compiling android-properties v0.2.2
   Compiling hashbrown v0.16.1
   Compiling hashbrown v0.15.5
   Compiling pin-project v1.2.0
   Compiling vtable v0.5.2 (/home/runner/work/_temp/slint/helper_crates/vtable)
   Compiling plenty-crypto v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-crypto)
   Compiling chrono v0.4.46
   Compiling plenty-model v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-model)
   Compiling rustls-webpki v0.103.17
   Compiling parley v0.13.0
   Compiling lyon_algorithms v1.0.22
   Compiling taffy v0.15.1
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/_temp/slint/internal/renderers/skia)
   Compiling http v1.6.0
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/_temp/slint/internal/core-macros)
   Compiling constant_time_eq v0.6.2
   Compiling sys-locale v0.3.2
   Compiling getrandom v0.4.4
   Compiling android-build v0.1.4
   Compiling slab v0.4.12
   Compiling ryu v1.0.23
   Compiling pin-weak v1.1.0
   Compiling extended v0.1.0
   Compiling scopeguard v1.2.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/_temp/slint/internal/core)
   Compiling symphonia-format-riff v0.6.1
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling pdf-writer v0.16.0
   Compiling ureq-proto v0.7.2
   Compiling skia-safe v0.157.0
   Compiling hashlink v0.10.0
   Compiling clru v0.6.3
   Compiling webpki-roots v1.0.12
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling accesskit_consumer v0.39.3
   Compiling symphonia-codec-pcm v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling utf8-zero v0.8.1
   Compiling fallible-iterator v0.3.0
   Compiling glow v0.18.0
   Compiling fallible-streaming-iterator v0.1.9
   Compiling ureq v3.6.0
   Compiling rusqlite v0.37.0
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling plenty-protocol v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-protocol)
   Compiling md-5 v0.10.6
   Compiling jiff-core v0.1.8
   Compiling typed-path v0.13.0
   Compiling qrcode v0.15.0
   Compiling jiff-tzdb v0.1.10
   Compiling zip v9.9.0
   Compiling jiff v0.2.46
   Compiling plenty-ui v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-ui)
   Compiling plenty-sync v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-sync)
   Compiling plenty-audio v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/_temp/slint/api/rs/build)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling holidays-rs v0.8.1
   Compiling calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/calendar)
   Compiling plenty-calendar v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/app)
   Compiling plenty-shell v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-shell)
   Compiling plenty-backup v0.25.0 (/home/runner/work/plenty-calendar/plenty-calendar/plenty-core/crates/plenty-backup)
   Compiling slint-macros v1.20.0 (/home/runner/work/_temp/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling calendar-logic v0.21.0 (/home/runner/work/plenty-calendar/plenty-calendar/crates/logic)
    Finished `release` profile [optimized] target(s) in 3m 08s
     Copying libraries to /home/runner/work/plenty-calendar/plenty-calendar/crates/app/jniLibs
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797388372444.json

FAILURE: Build failed with an exception.

* What went wrong:
A problem occurred configuring root project 'plenty-calendar'.
> Could not resolve all artifacts for configuration 'classpath'.
   > Could not resolve org.jetbrains.kotlin:kotlin-stdlib:2.4.10.
     Required by:
         buildscript of root project 'plenty-calendar'
      > Repository MavenRepo is disabled due to earlier error below:
         > Could not resolve com.google.protobuf:protobuf-java-util:3.25.5.
            > Could not get resource 'https://repo.maven.apache.org/maven2/com/google/protobuf/protobuf-java-util/3.25.5/protobuf-java-util-3.25.5.pom'.
               > Could not GET 'https://repo.maven.apache.org/maven2/com/google/protobuf/protobuf-java-util/3.25.5/protobuf-java-util-3.25.5.pom'.
                  > The server may not support the client's requested TLS protocol versions: (TLSv1.2, TLSv1.3). You may need to configure the client to allow other protocols to be used. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/build_environment.html#sec:gradle_system_properties in the Gradle documentation.
                     > Remote host terminated the handshake

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 9s
```
