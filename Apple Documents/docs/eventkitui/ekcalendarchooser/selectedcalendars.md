---
title: "selectedCalendars"
path: /documentation/eventkitui/ekcalendarchooser/selectedcalendars
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooser/selectedcalendars
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# selectedCalendars

*Instance Property*

The calendars selected by the user.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
var selectedCalendars: Set<EKCalendar> { get set }
```

## See Also

### Selecting a Calendar Type

- [`selectionStyle`](selectionstyle.md) — Determines whether to allow selection of multiple calendars.
- [`EKCalendarChooserSelectionStyle`](../ekcalendarchooserselectionstyle.md) — Indicates whether users may select a single calendar, or multiple calendars.
- [`EKCalendarChooserDisplayStyle`](../ekcalendarchooserdisplaystyle.md) — Indicates whether to display all calendars or writable calendars only.
