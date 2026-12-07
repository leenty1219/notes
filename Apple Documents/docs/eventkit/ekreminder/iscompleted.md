---
title: "isCompleted"
path: /documentation/eventkit/ekreminder/iscompleted
url: https://developer.apple.com/documentation/eventkit/ekreminder/iscompleted
kind: property
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# isCompleted

*Instance Property*

A Boolean value determining whether or not the reminder is marked completed.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var isCompleted: Bool { get set }
```

## Discussion

Setting this property to [`true`](../../swift/true.md) will set [`completionDate`](completiondate.md) to the current date; setting this property to [`false`](../../swift/false.md) will set `completionDate` to `nil`.

### Special Considerations

If the reminder was completed using a different client, you may encounter the case where this property is [`true`](../../swift/true.md), but `completionDate` is `nil`.

## See Also

### Accessing Reminder Properties

- [`EKReminderPriority`](../ekreminderpriority.md) — The priority of the reminder.
- [`priority`](priority.md) — The reminder’s priority.
- [`startDateComponents`](startdatecomponents.md) — The start date of the task.
- [`dueDateComponents`](duedatecomponents.md) — The date by which the reminder should be completed.
- [`completionDate`](completiondate.md) — The date on which the reminder was completed.
