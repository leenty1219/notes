---
title: "EKReminder"
path: /documentation/eventkit/ekreminder
url: https://developer.apple.com/documentation/eventkit/ekreminder
kind: class
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKReminder

*Class*

A class that represents a reminder in a calendar.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKReminder
```

## Mentioned in

- [Creating events and reminders](creating-events-and-reminders.md)

## Overview

Use the [`init(eventStore:)`](ekreminder/init(eventstore_)~2b1ebe.md) method to create a new reminder. Use the properties in the class to get and modify certain information about a reminder.

## Topics

### Creating a Reminder

- [`init(eventStore:)`](ekreminder/init(eventstore_)~2b1ebe.md) — Creates and returns a new reminder in the given event store.

### Accessing Reminder Properties

- [`EKReminderPriority`](ekreminderpriority.md) — The priority of the reminder.
- [`priority`](ekreminder/priority.md) — The reminder’s priority.
- [`startDateComponents`](ekreminder/startdatecomponents.md) — The start date of the task.
- [`dueDateComponents`](ekreminder/duedatecomponents.md) — The date by which the reminder should be completed.
- [`isCompleted`](ekreminder/iscompleted.md) — A Boolean value determining whether or not the reminder is marked completed.
- [`completionDate`](ekreminder/completiondate.md) — The date on which the reminder was completed.

## Relationships

### Inherits From

- [`EKCalendarItem`](ekcalendaritem.md) — An abstract superclass for calendar events and reminders.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Events and reminders

- [Creating events and reminders](creating-events-and-reminders.md) — Create and modify events and reminders in a person’s database.
- [Retrieving events and reminders](retrieving-events-and-reminders.md) — Fetch events and reminders from the Calendar database.
- [Updating with notifications](updating-with-notifications.md) — Register for notifications about changes and keep your app up to date.
- [Managing location-based reminders](managing-location-based-reminders.md) — Access reminders set up with geofence-enabled alarms on a person’s calendars.
- [`EKEvent`](ekevent.md) — A class that represents an event in a calendar.
