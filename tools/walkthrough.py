#!/usr/bin/env python3
"""
Plenty Calendar's own walk-through, on an Android emulator (the "Walkthrough" workflow). The shared screen check
taps everything it can find; this one goes through Calendar's own flows step by step, the way a person would, and
takes a picture at each step:

  - the bottom bar: Calendars, the view button, +, Today and Menu, each menu opened
  - every view picked from the view button (the button's icon and name follow)
  - everything on the + menu: a new event, a new task, a new calendar (made for real), a linked calendar, files
  - the Calendars panel, holding a calendar, editing it, deleting it, and finding it in the recycle bin
  - everything on Menu
  - Settings: the main page, Calendars, Phone accounts, Your data
  - the main screen, the panel and the menus again in dark mode

Usage: walkthrough.py <apk> <out dir> (needs the shared check's tools at .screens/plenty-apps/tools)
"""
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.getcwd(), ".screens", "plenty-apps", "tools"))
import screens as s  # noqa: E402  (reads the apk and out dir from argv)

problems = s.problems


def check(where):
    crash = s.crashed()
    if crash:
        problems.append(f"CRASH at **{where}**\n```\n{crash}\n```")
        s.note(f"- {where}: **crashed**")
        s.launch()
        return False
    return True


def tap_text(text, where, must=True):
    n = s.find(text, clickable_only=True)
    if n is None:
        n = s.find_scrolling(text)
    if n is None:
        if must:
            problems.append(f"Couldn't find **{text}** ({where})")
            s.shot(f"{where}: no {text}")
        return False
    s.tap(n)
    return check(f"{where} > {text}")


def hold_text(text, where):
    n = s.find(text)
    if n is None:
        problems.append(f"Couldn't find **{text}** to hold ({where})")
        return False
    b = s.bounds(n)
    cx, cy = (b[0] + b[2]) // 2, (b[1] + b[3]) // 2
    s.shell(f"input swipe {cx} {cy} {cx} {cy} 900")
    time.sleep(1.2)
    return check(f"{where} > hold {text}")


def hide_keyboard():
    """Back, only when the keyboard is up (with no keyboard, Back would close the dialog instead)."""
    if "mInputShown=true" in (s.shell("dumpsys input_method | grep mInputShown") or ""):
        s.back()


def home():
    """Back to the main screen with nothing open over it (the app started afresh: a menu or panel left open by a
    step can't spill into the next one)."""
    s.shell(f"am force-stop {s.PKG}")
    s.launch()


def bar(mode):
    s.note(f"\n### {mode}: the bottom bar\n")
    home()
    s.shot(f"{mode}: main screen")
    for name in ("Calendars", "Month", "Add", "Today", "Menu"):
        if tap_text(name, f"{mode}: bottom bar"):
            s.shot(f"{mode}: bottom bar {name}")
        home()


def views(mode):
    s.note(f"\n### {mode}: every view\n")
    current = "Month"
    for view in ("Day", "Week", "Agenda", "Year", "Month"):
        home()
        if not tap_text(current, f"{mode}: view button"):
            return
        if tap_text(view, f"{mode}: view menu"):
            s.shot(f"{mode}: {view} view")
            current = view
            # the button shows the view picked
            if s.find(view, clickable_only=True) is None:
                problems.append(f"After picking **{view}**, the view button doesn't say {view}")


def add_menu(mode):
    s.note(f"\n### {mode}: the + menu\n")
    for item in ("New event", "New task", "Add a linked calendar", "Bring in calendar files"):
        home()
        if tap_text("Add", f"{mode}: +") and tap_text(item, f"{mode}: + menu", must=item != "New task"):
            time.sleep(1.5)
            s.shot(f"{mode}: + {item}")
        s.back()
        s.back()
    # a new calendar, made for real
    home()
    if tap_text("Add", f"{mode}: +") and tap_text("New calendar", f"{mode}: + menu"):
        # the keyboard comes up only once the name is tapped (0.20.0)
        tap_text("Title", f"{mode}: new calendar")
        time.sleep(1.5)  # the keyboard comes up first, or the letters go nowhere
        s.shell("input text Footy")
        time.sleep(0.8)
        hide_keyboard()
        s.shot(f"{mode}: new calendar Footy")
        tap_text("OK", f"{mode}: new calendar")
        s.shot(f"{mode}: after making Footy")


def calendars(mode, delete):
    s.note(f"\n### {mode}: the Calendars panel\n")
    home()
    if not tap_text("Calendars", f"{mode}: bottom bar"):
        return
    s.shot(f"{mode}: Calendars panel")
    if not delete:
        return
    # ⋮ (or holding it): Edit, Send a copy, and Delete calendar at the bottom (0.20.0)
    if tap_text("Options for Footy", f"{mode}: Calendars panel", must=False) or hold_text("Footy", f"{mode}: Calendars panel"):
        time.sleep(1)
        s.shot(f"{mode}: Footy's menu")
        if tap_text("Delete calendar", f"{mode}: Footy menu"):
            s.shot(f"{mode}: delete Footy?")
            if tap_text("Delete calendar", f"{mode}: delete Footy?"):
                time.sleep(2)
                s.shot(f"{mode}: Footy deleted")
    home()
    if tap_text("Calendars", f"{mode}: bottom bar"):
        s.shot(f"{mode}: Calendars panel after deleting")
        if s.find("Footy") is not None:
            problems.append("Footy was still in the Calendars panel after it was deleted")
    # the first calendar can only be hidden
    if tap_text("Options for Local calendar", f"{mode}: Calendars panel", must=False) or hold_text("Local calendar", f"{mode}: Calendars panel"):
        time.sleep(1)
        s.shot(f"{mode}: Local calendar's menu")
        if tap_text("Hide calendar", f"{mode}: Local calendar menu"):
            s.shot(f"{mode}: hide Local calendar?")
            s.back()
    home()


def menu(mode):
    s.note(f"\n### {mode}: Menu\n")
    for item in ("Go to date", "Print", "Manage holidays", "Add contact birthdays", "Add contact anniversaries"):
        home()
        if tap_text("Menu", f"{mode}: bottom bar") and tap_text(item, f"{mode}: Menu"):
            time.sleep(1.5)
            s.shot(f"{mode}: Menu {item}")
        s.back()
        s.back()


def settings(mode):
    s.note(f"\n### {mode}: Settings\n")
    home()
    tap_text("Settings", f"{mode}: top bar")
    s.shot(f"{mode}: settings")
    s.scroll_down()
    s.shot(f"{mode}: settings, further down")
    s.scroll_down()
    s.shot(f"{mode}: settings, the end")
    for page in ("Calendars", "Phone accounts", "Your data", "Recycle bin"):
        home()
        tap_text("Settings", f"{mode}: top bar")
        if tap_text(page, f"{mode}: settings"):
            s.shot(f"{mode}: settings {page}")
            s.scroll_down()
            s.shot(f"{mode}: settings {page}, further down")
            s.scroll_down()
            s.shot(f"{mode}: settings {page}, the end")
        s.back()


def main():
    s.adb("install", "-r", "-g", s.APK, timeout=300)
    s.adb("logcat", "-c", "-b", "all")
    s.shell("settings put global window_animation_scale 0; settings put global transition_animation_scale 0; settings put global animator_duration_scale 0")
    s.shell("cmd uimode night no")
    s.screen_size()
    s.launch()
    s.first_open("light")
    bar("light")
    views("light")
    add_menu("light")
    calendars("light", delete=True)
    menu("light")
    settings("light")
    s.shell("cmd uimode night yes")
    s.shell(f"am force-stop {s.PKG}")
    s.launch()
    bar("dark")
    calendars("dark", delete=False)
    settings("dark")
    s.shell("cmd uimode night no")
    with open(os.path.join(s.OUT, "report.md"), "w") as f:
        f.write(f"# Walkthrough: {s.PKG}\n\n")
        f.write("## Problems\n\n" + ("\n".join(f"- {p}" for p in problems) if problems else "None found.") + "\n")
        f.write("\n".join(s.report))
    print(f"{len(problems)} problems")


if __name__ == "__main__":
    main()
