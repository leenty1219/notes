---
title: "calendarChooserDidFinish(_:)"
path: /documentation/eventkitui/ekcalendarchooserdelegate/calendarchooserdidfinish(_:)
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooserdelegate/calendarchooserdidfinish(_:)
kind: method
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# calendarChooserDidFinish(_:)

*Instance Method*

Sent when a user selects one or more calendars.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
optional func calendarChooserDidFinish(_ calendarChooser: EKCalendarChooser)
```

## Parameters

- `calendarChooser`: The calendar chooser that sent this message.

## See Also

### Selecting Calendars

- [`calendarChooserSelectionDidChange(_:)`](calendarchooserselectiondidchange(__)~7e21b9.md) — Sent when a user changes the selection.
- [`calendarChooserDidCancel(_:)`](calendarchooserdidcancel(__)~80f954.md) — Sent when the user cancels a calendar selection.
