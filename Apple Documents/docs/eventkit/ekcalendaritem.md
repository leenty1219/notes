---
title: "EKCalendarItem"
path: /documentation/eventkit/ekcalendaritem
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem
kind: class
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKCalendarItem

*Class*

An abstract superclass for calendar events and reminders.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKCalendarItem
```

## Mentioned in

- [Creating a recurring event](creating-a-recurring-event.md)
- [Creating events and reminders](creating-events-and-reminders.md)

## Overview

The `EKCalendarItem` is a an abstract superclass for calendar events and reminders. This class provides common properties and methods for accessing properties of calendar items such as the ability to set the calendar, title, and location, as well as support for attaching notes, displaying attendees, setting multiple alarms, and specifying recurrence rules.

## Topics

### Accessing Calendar Items

- [`calendarItemIdentifier`](ekcalendaritem/calendaritemidentifier.md) — The calendar item’s unique identifier.
- [`calendarItemExternalIdentifier`](ekcalendaritem/calendaritemexternalidentifier.md) — The calendar item’s external identifier as provided by the calendar server.
- [`uuid`](ekcalendaritem/uuid.md) — The calendar item’s unique identifier. *(deprecated)*

### Accessing Calendar Item Properties

- [`calendar`](ekcalendaritem/calendar.md) — The calendar for the calendar item.
- [`title`](ekcalendaritem/title.md) — The title for the calendar item.
- [`location`](ekcalendaritem/location.md) — The location associated with the calendar item.
- [`creationDate`](ekcalendaritem/creationdate.md) — The date that this calendar item was created.
- [`lastModifiedDate`](ekcalendaritem/lastmodifieddate.md) — The date that the calendar item was last modified.
- [`timeZone`](ekcalendaritem/timezone.md) — The time zone for the calendar item.
- [`url`](ekcalendaritem/url.md) — The URL for the calendar item.

### Attaching Notes

- [`hasNotes`](ekcalendaritem/hasnotes.md) — A Boolean value that indicates whether the calendar item has notes.
- [`notes`](ekcalendaritem/notes.md) — The notes associated with the calendar item.

### Displaying Attendees

- [`hasAttendees`](ekcalendaritem/hasattendees.md) — A Boolean value that indicates whether the calendar item has attendees.
- [`attendees`](ekcalendaritem/attendees.md) — The attendees associated with the calendar item, as an array of [`EKParticipant`](ekparticipant.md) objects.

### Adding and Removing Alarms

- [`hasAlarms`](ekcalendaritem/hasalarms.md) — A Boolean value that indicates whether the calendar item has alarms.
- [`addAlarm(_:)`](ekcalendaritem/addalarm(__)~fa792a.md) — Adds an alarm to the receiver.
- [`removeAlarm(_:)`](ekcalendaritem/removealarm(__)~b67931.md) — Removes an alarm from the calendar item.
- [`alarms`](ekcalendaritem/alarms.md) — The alarms associated with the calendar item, as an array of [`EKAlarm`](ekalarm.md) objects.

### Setting Recurrence Rules

- [`hasRecurrenceRules`](ekcalendaritem/hasrecurrencerules.md) — A Boolean value that indicates whether the calendar item has recurrence rules.
- [`addRecurrenceRule(_:)`](ekcalendaritem/addrecurrencerule(__)~61e0ad.md) — Adds a recurrence rule to the recurrence rule array.
- [`removeRecurrenceRule(_:)`](ekcalendaritem/removerecurrencerule(__)~70c50f.md) — Removes a recurrence rule from the recurrence rule array.
- [`recurrenceRules`](ekcalendaritem/recurrencerules.md) — The recurrence rules for the calendar item.

## Relationships

### Inherits From

- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.

### Inherited By

- [`EKEvent`](ekevent.md) — A class that represents an event in a calendar.
- [`EKReminder`](ekreminder.md) — A class that represents a reminder in a calendar.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Common objects

- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.
- [`EKSource`](eksource.md) — An abstract superclass that represents the account a calendar belongs to.
