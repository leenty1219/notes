---
title: "selectionStyle"
path: /documentation/eventkitui/ekcalendarchooser/selectionstyle
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooser/selectionstyle
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# selectionStyle

*Instance Property*

Determines whether to allow selection of multiple calendars.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
var selectionStyle: EKCalendarChooserSelectionStyle { get }
```

## Discussion

Possible values are described in [`EKCalendarChooserSelectionStyle`](../ekcalendarchooserselectionstyle.md).

## See Also

### Selecting a Calendar Type

- [`selectedCalendars`](selectedcalendars.md) — The calendars selected by the user.
- [`EKCalendarChooserSelectionStyle`](../ekcalendarchooserselectionstyle.md) — Indicates whether users may select a single calendar, or multiple calendars.
- [`EKCalendarChooserDisplayStyle`](../ekcalendarchooserdisplaystyle.md) — Indicates whether to display all calendars or writable calendars only.
