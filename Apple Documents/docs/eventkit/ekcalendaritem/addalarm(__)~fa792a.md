---
title: "addAlarm(_:)"
path: /documentation/eventkit/ekcalendaritem/addalarm(_:)
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/addalarm(_:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# addAlarm(_:)

*Instance Method*

Adds an alarm to the receiver.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func addAlarm(_ alarm: EKAlarm)
```

## Parameters

- `alarm`: The alarm to be added.

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)
- [Setting an alarm](../setting-an-alarm.md)

## See Also

### Adding and Removing Alarms

- [`hasAlarms`](hasalarms.md) — A Boolean value that indicates whether the calendar item has alarms.
- [`removeAlarm(_:)`](removealarm(__)~b67931.md) — Removes an alarm from the calendar item.
- [`alarms`](alarms.md) — The alarms associated with the calendar item, as an array of [`EKAlarm`](../ekalarm.md) objects.
