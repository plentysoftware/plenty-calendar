# walkthrough-p2-calendar: cancelled

- commit: 9ed5438b5dff4eb91e31c34c39b731f5c38b2b9b
- ref: p2-calendar
- run: https://github.com/plentysoftware/plenty-calendar/actions/runs/47601638172
- time: 2026-12-06T03:18:24Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-calendar/plenty-calendar/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileDebugJavaWithJavac
> Task :plenty-apps:commons:compressDebugJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug
> Task :app:mergeLibDexFossDebug

> Task :app:kspFossDebugKotlin
w: [ksp] /home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/models/Task.kt:20: task_id column references a foreign key but it is not part of an index. This may trigger full table scans whenever parent table is modified so you are highly advised to create an index that covers this column.

> Task :app:compileFossDebugKotlin
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/build/generated/ksp/fossDebug/kotlin/org/fossify/calendar/interfaces/EventsDao_Impl.kt:3685:23 This declaration overrides a deprecated member but is not marked as deprecated itself. Add the '@Deprecated' annotation or suppress the diagnostic.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/EventActivity.kt:351:22 'fun getSerializable(p0: String?): Serializable?' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/EventActivity.kt:401:39 'fun getSerializableExtra(p0: String!): Serializable?' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/EventActivity.kt:1860:23 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/EventActivity.kt:2048:13 'fun startActivityForResult(p0: Intent, p1: Int): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/EventActivity.kt:2198:27 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/EventActivity.kt:2260:26 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/MainActivity.kt:1060:37 Only safe (?.) or non-null asserted (!!.) calls are allowed on a nullable receiver of type 'Date?'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/MainActivity.kt:1161:37 Only safe (?.) or non-null asserted (!!.) calls are allowed on a nullable receiver of type 'Date?'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/SelectTimeZoneActivity.kt:80:24 'static fun setOnActionExpandListener(p0: MenuItem!, p1: MenuItemCompat.OnActionExpandListener!): MenuItem!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/SelectTimeZoneActivity.kt:80:91 'interface OnActionExpandListener : Any' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/SimpleActivity.kt:24:32 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/SimpleActivity.kt:64:63 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/SnoozeReminderActivity.kt:35:9 'fun overridePendingTransition(p0: Int, p1: Int): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/TaskActivity.kt:301:21 'fun getSerializable(p0: String?): Serializable?' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/WidgetDateConfigureActivity.kt:68:37 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/WidgetListConfigureActivity.kt:105:37 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/activities/WidgetMonthlyConfigureActivity.kt:86:37 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/DayEventsAdapter.kt:80:23 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/EventListAdapter.kt:117:46 Unchecked cast of 'Any' to 'ArrayList<ListItem>'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/EventListAdapter.kt:127:23 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/EventListAdapter.kt:213:105 Unchecked cast of 'List<ListItem>' to 'List<ListEvent>'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/EventListAdapter.kt:214:58 Cast is redundant.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/FilterCalendarAdapter.kt:76:51 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/ManageCalendarsAdapter.kt:152:28 Unchecked cast of 'List<Long?>' to 'ArrayList<Long>'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyDayPagerAdapter.kt:14:5 'constructor(p0: FragmentManager): FragmentStatePagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyDayPagerAdapter.kt:14:5 'class FragmentStatePagerAdapter : PagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyMonthDayPagerAdapter.kt:13:130 'constructor(p0: FragmentManager): FragmentStatePagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyMonthDayPagerAdapter.kt:13:130 'class FragmentStatePagerAdapter : PagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyMonthPagerAdapter.kt:13:127 'constructor(p0: FragmentManager): FragmentStatePagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyMonthPagerAdapter.kt:13:127 'class FragmentStatePagerAdapter : PagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyWeekPagerAdapter.kt:14:5 'constructor(p0: FragmentManager): FragmentStatePagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyWeekPagerAdapter.kt:14:5 'class FragmentStatePagerAdapter : PagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyYearPagerAdapter.kt:13:115 'constructor(p0: FragmentManager): FragmentStatePagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/MyYearPagerAdapter.kt:13:115 'class FragmentStatePagerAdapter : PagerAdapter' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/QuickFilterCalendarAdapter.kt:144:51 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/adapters/SelectTimeZoneAdapter.kt:28:42 Unchecked cast of 'Any' to 'ArrayList<MyTimeZone>'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:93:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:104:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:112:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:120:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:129:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:137:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:146:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:154:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:162:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/databases/EventsDatabase.kt:178:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/dialogs/DateTimePatternInfoDialog.kt:14:75 Lambda expression is never invoked. To create a scoped block, use 'run { ... }'.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/Context.kt:175:11 'fun notifyAppWidgetViewDataChanged(p0: IntArray!, p1: Int): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/Context.kt:540:27 'var reminderSoundUri: String' is deprecated. Not used on Oreo+ devices.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/Context.kt:549:28 'var lastSoundUri: String' is deprecated. Not used on Oreo+ devices.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/Context.kt:560:16 'var lastSoundUri: String' is deprecated. Not used on Oreo+ devices.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/Context.kt:824:38 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/Context.kt:1116:14 'fun updateTaskCompletion(id: Long, newFlags: Int): Unit' is deprecated. Use Context.updateTaskCompletion() instead unless you know what you are doing.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/extensions/TextView.kt:13:28 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/DayFragment.kt:140:45 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/DayFragment.kt:143:13 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/DayFragment.kt:146:17 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/EventListFragment.kt:296:13 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/EventListFragment.kt:299:17 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/MonthFragment.kt:160:45 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/WeekFragment.kt:127:34 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/WeekFragment.kt:290:45 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/WeekFragment.kt:841:38 'fun startDrag(p0: ClipData!, p1: View.DragShadowBuilder!, p2: Any!, p3: Int): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/WeekFragmentsHolder.kt:284:40 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/WeekFragmentsHolder.kt:295:13 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/WeekFragmentsHolder.kt:298:17 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/fragments/YearFragment.kt:102:45 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/Config.kt:323:74 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/EventsHelper.kt:571:39 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/IcsImporter.kt:547:36 'fun getColor(p0: Int): Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/MyWidgetDateProvider.kt:30:30 'fun notifyAppWidgetViewDataChanged(p0: Int, p1: Int): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/MyWidgetListProvider.kt:74:27 'fun setRemoteAdapter(p0: Int, p1: Intent!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/MyWidgetListProvider.kt:84:34 'fun notifyAppWidgetViewDataChanged(p0: Int, p1: Int): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/helpers/MyWidgetListProvider.kt:145:27 'fun setRemoteAdapter(p0: Int, p1: Intent!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/jobs/CalDAVUpdateListener.kt:22:28 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/models/Event.kt:204:55 Redundant call of conversion method.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/models/Event.kt:211:80 Redundant call of conversion method.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/services/MarkCompletedService.kt:12:30 'constructor(p0: String!): IntentService' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/services/MarkCompletedService.kt:12:30 'class IntentService : Service' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/services/SnoozeService.kt:10:23 'constructor(p0: String!): IntentService' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/services/SnoozeService.kt:10:23 'class IntentService : Service' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calendar/plenty-calendar/app/src/main/kotlin/org/fossify/calendar/services/SnoozeService.kt:11:18 This declaration overrides a deprecated member but is not marked as deprecated itself. Add the '@Deprecated' annotation or suppress the diagnostic.

> Task :app:compileFossDebugJavaWithJavac
> Task :app:compressFossDebugJavaRes
> Task :app:mergeFossDebugJavaResource
> Task :app:dexBuilderFossDebug
> Task :app:mergeProjectDexFossDebug
> Task :app:packageFossDebug
> Task :app:createFossDebugApkListingFileRedirect
> Task :app:assembleFossDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796526609482.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-calendar/plenty-calendar/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 2m 32s
66 actionable tasks: 66 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
```
