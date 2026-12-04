---
title: "alarms"
path: /documentation/eventkit/ekcalendaritem/alarms
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/alarms
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# alarms

*Instance Property*

The alarms associated with the calendar item, as an array of [`EKAlarm`](../ekalarm.md) objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var alarms: [EKAlarm]? { get set }
```

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)

## Discussion

This property is `nil` if the calendar item has no alarms.

## See Also

### Adding and Removing Alarms

- [`hasAlarms`](hasalarms.md) — A Boolean value that indicates whether the calendar item has alarms.
- [`addAlarm(_:)`](addalarm(__)~fa792a.md) — Adds an alarm to the receiver.
- [`removeAlarm(_:)`](removealarm(__)~b67931.md) — Removes an alarm from the calendar item.
