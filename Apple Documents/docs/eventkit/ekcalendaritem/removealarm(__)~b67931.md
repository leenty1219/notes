---
title: "removeAlarm(_:)"
path: /documentation/eventkit/ekcalendaritem/removealarm(_:)
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/removealarm(_:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# removeAlarm(_:)

*Instance Method*

Removes an alarm from the calendar item.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAlarm(_ alarm: EKAlarm)
```

## Parameters

- `alarm`: The alarm to be removed.

## Mentioned in

- [Setting an alarm](../setting-an-alarm.md)

## See Also

### Adding and Removing Alarms

- [`hasAlarms`](hasalarms.md) — A Boolean value that indicates whether the calendar item has alarms.
- [`addAlarm(_:)`](addalarm(__)~fa792a.md) — Adds an alarm to the receiver.
- [`alarms`](alarms.md) — The alarms associated with the calendar item, as an array of [`EKAlarm`](../ekalarm.md) objects.
