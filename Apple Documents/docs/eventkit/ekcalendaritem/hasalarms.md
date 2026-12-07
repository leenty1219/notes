---
title: "hasAlarms"
path: /documentation/eventkit/ekcalendaritem/hasalarms
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/hasalarms
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# hasAlarms

*Instance Property*

A Boolean value that indicates whether the calendar item has alarms.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var hasAlarms: Bool { get }
```

## Discussion

If [`true`](../../swift/true.md), the calendar item has alarms; otherwise it does not.

## See Also

### Adding and Removing Alarms

- [`addAlarm(_:)`](addalarm(__)~fa792a.md) — Adds an alarm to the receiver.
- [`removeAlarm(_:)`](removealarm(__)~b67931.md) — Removes an alarm from the calendar item.
- [`alarms`](alarms.md) — The alarms associated with the calendar item, as an array of [`EKAlarm`](../ekalarm.md) objects.
