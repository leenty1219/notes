---
title: "EKReminderPriority"
path: /documentation/eventkit/ekreminderpriority
url: https://developer.apple.com/documentation/eventkit/ekreminderpriority
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKReminderPriority

*Enumeration*

The priority of the reminder.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKReminderPriority
```

## Topics

### Constants

- [`EKReminderPriority.none`](ekreminderpriority/none.md) — The reminder has no priority set.
- [`EKReminderPriority.high`](ekreminderpriority/high.md) — The reminder is high priority.
- [`EKReminderPriority.medium`](ekreminderpriority/medium.md) — The reminder is medium priority.
- [`EKReminderPriority.low`](ekreminderpriority/low.md) — The reminder is low priority.

### Initializers

- [`init(rawValue:)`](ekreminderpriority/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Reminder Properties

- [`priority`](ekreminder/priority.md) — The reminder’s priority.
- [`startDateComponents`](ekreminder/startdatecomponents.md) — The start date of the task.
- [`dueDateComponents`](ekreminder/duedatecomponents.md) — The date by which the reminder should be completed.
- [`isCompleted`](ekreminder/iscompleted.md) — A Boolean value determining whether or not the reminder is marked completed.
- [`completionDate`](ekreminder/completiondate.md) — The date on which the reminder was completed.
