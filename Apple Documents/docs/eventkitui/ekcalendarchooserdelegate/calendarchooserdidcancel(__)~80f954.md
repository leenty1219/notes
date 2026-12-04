---
title: "calendarChooserDidCancel(_:)"
path: /documentation/eventkitui/ekcalendarchooserdelegate/calendarchooserdidcancel(_:)
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooserdelegate/calendarchooserdidcancel(_:)
kind: method
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# calendarChooserDidCancel(_:)

*Instance Method*

Sent when the user cancels a calendar selection.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
optional func calendarChooserDidCancel(_ calendarChooser: EKCalendarChooser)
```

## Parameters

- `calendarChooser`: The calendar chooser that sent this message.

## See Also

### Selecting Calendars

- [`calendarChooserDidFinish(_:)`](calendarchooserdidfinish(__)~9fc29b.md) — Sent when a user selects one or more calendars.
- [`calendarChooserSelectionDidChange(_:)`](calendarchooserselectiondidchange(__)~7e21b9.md) — Sent when a user changes the selection.
