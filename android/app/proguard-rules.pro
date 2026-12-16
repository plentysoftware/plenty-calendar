# plenty-shell's classes are called from Rust over JNI by name (the widgets, the tile, reminders, the calendar store,
# contacts, the pickers): never renamed or dropped. The app's own stubs keep 0.20.4's names (the three widget
# providers, the reschedule receiver, the settings entry) and the tile's, all named in the manifest.
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.calendar.** { *; }
-keep class org.plentysoftware.connect.** { *; }
-keep class org.fossify.calendar.** { *; }
# zxing-android-embedded's ScanContract names androidx.activity's ActivityResultContract, which isn't in the app
# (Plenty Core's shell starts the scanner by intent, never through ScanContract); R8 stopped the release build on it.
-dontwarn androidx.activity.result.contract.ActivityResultContract
