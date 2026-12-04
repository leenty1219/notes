---
title: "startDateComponents"
path: /documentation/eventkit/ekreminder/startdatecomponents
url: https://developer.apple.com/documentation/eventkit/ekreminder/startdatecomponents
kind: property
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# startDateComponents

*Instance Property*

The start date of the task.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var startDateComponents: DateComponents? { get set }
```

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)

## Discussion

The use of date components allows the start date and its time zone to be represented in a single property. A `nil` time zone represents a floating date. Setting a date component without an hour, minute and second component will set the reminder to be an all-day reminder. If this property is set, the calendar must be set to `NSGregorianCalendar`; otherwise an exception is raised.

The start date components’s `timeZone` property corresponds to the [`timeZone`](../ekcalendaritem/timezone.md) property on `EKCalendarItem`. A change in one value will cause a change in the other. Setting the time zone directly on the components does not guarantee that your changes will be saved; instead, pull this property from the reminder, set the time zone on it, and assign it back to the reminder:

```objc
NSDateComponents *start = myEKReminder.startDateComponents;
start.timeZone = myNSTimeZone;
myEKReminder.startDateComponents = start;
```

## See Also

### Accessing Reminder Properties

- [`EKReminderPriority`](../ekreminderpriority.md) — The priority of the reminder.
- [`priority`](priority.md) — The reminder’s priority.
- [`dueDateComponents`](duedatecomponents.md) — The date by which the reminder should be completed.
- [`isCompleted`](iscompleted.md) — A Boolean value determining whether or not the reminder is marked completed.
- [`completionDate`](completiondate.md) — The date on which the reminder was completed.
