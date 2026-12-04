---
title: "EKCalendarChooserDelegate"
path: /documentation/eventkitui/ekcalendarchooserdelegate
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooserdelegate
kind: protocol
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKCalendarChooserDelegate

*Protocol*

Methods a calendar chooser’s delegate may use to receive notifications.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
protocol EKCalendarChooserDelegate : NSObjectProtocol
```

## Topics

### Selecting Calendars

- [`calendarChooserDidFinish(_:)`](ekcalendarchooserdelegate/calendarchooserdidfinish(__)~9fc29b.md) — Sent when a user selects one or more calendars.
- [`calendarChooserSelectionDidChange(_:)`](ekcalendarchooserdelegate/calendarchooserselectiondidchange(__)~7e21b9.md) — Sent when a user changes the selection.
- [`calendarChooserDidCancel(_:)`](ekcalendarchooserdelegate/calendarchooserdidcancel(__)~80f954.md) — Sent when the user cancels a calendar selection.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Managing Calendar Selection

- [`delegate`](ekcalendarchooser/delegate.md) — The calendar chooser’s delegate.
