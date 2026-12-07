---
title: "completionDate"
path: /documentation/eventkit/ekreminder/completiondate
url: https://developer.apple.com/documentation/eventkit/ekreminder/completiondate
kind: property
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# completionDate

*Instance Property*

The date on which the reminder was completed.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var completionDate: Date? { get set }
```

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)

## Discussion

Setting this property to a date will set [`isCompleted`](iscompleted.md) to [`true`](../../swift/true.md); setting this property to `nil` will set `completed` to [`false`](../../swift/false.md).

## See Also

### Accessing Reminder Properties

- [`EKReminderPriority`](../ekreminderpriority.md) — The priority of the reminder.
- [`priority`](priority.md) — The reminder’s priority.
- [`startDateComponents`](startdatecomponents.md) — The start date of the task.
- [`dueDateComponents`](duedatecomponents.md) — The date by which the reminder should be completed.
- [`isCompleted`](iscompleted.md) — A Boolean value determining whether or not the reminder is marked completed.
