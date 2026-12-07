---
title: "EKEvent"
path: /documentation/eventkit/ekevent
url: https://developer.apple.com/documentation/eventkit/ekevent
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKEvent

*Class*

A class that represents an event in a calendar.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKEvent
```

## Mentioned in

- [Creating events and reminders](creating-events-and-reminders.md)
- [Retrieving events and reminders](retrieving-events-and-reminders.md)

## Overview

Use the [`init(eventStore:)`](ekevent/init(eventstore_)~2b1ebe.md) method to create a new event. Use the properties in the class to get and modify certain information about an event. Other properties, such as the event’s title and calendar, are inherited from the parent class [`EKCalendarItem`](ekcalendaritem.md).

## Topics

### Creating Events

- [`init(eventStore:)`](ekevent/init(eventstore_)~2b1ebe.md) — Creates and returns a new event belonging to a specified event store.

### Scheduling Events

- [`EKEventStatus`](ekeventstatus.md) — The event’s status.
- [`EKEventAvailability`](ekeventavailability.md) — The event’s availability setting for scheduling purposes.

### Comparing Events

- [`compareStartDate(with:)`](ekevent/comparestartdate(with_)~1ff87e.md) — Compares the start date of the receiving event with the start date of another event.

### Accessing Event Properties

- [`eventIdentifier`](ekevent/eventidentifier.md) — A unique identifier for the event.
- [`availability`](ekevent/availability.md) — The availability setting for the event.
- [`startDate`](ekevent/startdate.md) — The start date of the event.
- [`endDate`](ekevent/enddate.md) — The end date for the event.
- [`isAllDay`](ekevent/isallday.md) — A Boolean value that indicates whether the event is an all-day event.
- [`occurrenceDate`](ekevent/occurrencedate.md) — The original occurrence date of an event if it is part of a recurring series.
- [`isDetached`](ekevent/isdetached.md) — A Boolean value that indicates whether an event is a detached instance of a repeating event.
- [`organizer`](ekevent/organizer.md) — The organizer associated with the event.
- [`status`](ekevent/status.md) — The status of the event.
- [`birthdayContactIdentifier`](ekevent/birthdaycontactidentifier.md) — The contact identifier of the person for this birthday event.
- [`structuredLocation`](ekevent/structuredlocation.md) — The event’s location with a potential geocoordinate.
- [`birthdayPersonID`](ekevent/birthdaypersonid.md) — The Address Book framework record identifier of the person for this birthday event. *(deprecated)*
- [`birthdayPersonUniqueID`](ekevent/birthdaypersonuniqueid.md) — The Address Book framework record identifier of the person for this birthday event. *(deprecated)*

### Refreshing Event Data

- [`refresh()`](ekevent/refresh().md) — Updates the event’s data with the current information in the Calendar database.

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
- [`EKReminder`](ekreminder.md) — A class that represents a reminder in a calendar.
