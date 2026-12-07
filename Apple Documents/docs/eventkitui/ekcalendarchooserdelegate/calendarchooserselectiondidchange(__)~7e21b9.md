---
title: "calendarChooserSelectionDidChange(_:)"
path: /documentation/eventkitui/ekcalendarchooserdelegate/calendarchooserselectiondidchange(_:)
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooserdelegate/calendarchooserselectiondidchange(_:)
kind: method
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# calendarChooserSelectionDidChange(_:)

*Instance Method*

Sent when a user changes the selection.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
optional func calendarChooserSelectionDidChange(_ calendarChooser: EKCalendarChooser)
```

## Parameters

- `calendarChooser`: The calendar chooser that sent this message.

## Discussion

Use the [`selectedCalendars`](../ekcalendarchooser/selectedcalendars.md) property to get the current selection.

## See Also

### Selecting Calendars

- [`calendarChooserDidFinish(_:)`](calendarchooserdidfinish(__)~9fc29b.md) — Sent when a user selects one or more calendars.
- [`calendarChooserDidCancel(_:)`](calendarchooserdidcancel(__)~80f954.md) — Sent when the user cancels a calendar selection.
