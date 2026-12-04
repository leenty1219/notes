---
title: "EKCalendar"
path: /documentation/eventkit/ekcalendar
url: https://developer.apple.com/documentation/eventkit/ekcalendar
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKCalendar

*Class*

A class that represents a calendar in EventKit.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKCalendar
```

## Mentioned in

- [Retrieving events and reminders](retrieving-events-and-reminders.md)

## Overview

Use the properties in this class to get attributes about a calendar, such as its title and type. Use the [`init(for:eventStore:)`](ekcalendar/init(for_eventstore_)~ad8954.md) method to create a calendar object.

## Topics

### Creating Calendars

- [`init(for:eventStore:)`](ekcalendar/init(for_eventstore_)~ad8954.md) — Creates a new calendar that can contain the given entity type.
- [`init(eventStore:)`](ekcalendar/init(eventstore_)~2b1ebe.md) — Creates and returns a calendar belonging to a specified event store. *(deprecated)*

### Accessing Calendar Properties

- [`EKCalendarType`](ekcalendartype.md) — Possible calendar types.
- [`EKCalendarEventAvailabilityMask`](ekcalendareventavailabilitymask.md) — A bitmask indicating the event availability settings that the calendar can support.
- [`allowsContentModifications`](ekcalendar/allowscontentmodifications.md) — A Boolean value that indicates whether you can add, edit, and delete items in the calendar.
- [`cgColor`](ekcalendar/cgcolor.md) — The calendar’s color.
- [`color`](ekcalendar/color.md) — The calendar’s color.
- [`isImmutable`](ekcalendar/isimmutable.md) — A Boolean value indicating whether the calendar’s properties can be edited or deleted.
- [`title`](ekcalendar/title.md) — The calendar’s title.
- [`type`](ekcalendar/type.md) — The calendar’s type.
- [`allowedEntityTypes`](ekcalendar/allowedentitytypes.md) — The entity types this calendar can contain.
- [`source`](ekcalendar/source.md) — The source object representing the account to which this calendar belongs.
- [`isSubscribed`](ekcalendar/issubscribed.md) — A Boolean value indicating whether the calendar is a subscribed calendar.
- [`supportedEventAvailabilities`](ekcalendar/supportedeventavailabilities.md) — The event availability settings supported by this calendar, as indicated by a bitmask.
- [`calendarIdentifier`](ekcalendar/calendaridentifier.md) — A unique identifier for the calendar.
- [`DATETIME_COMPONENTS_DO_NOT_USE()`](datetime_components_do_not_use().md) — A deprecated function. *(deprecated)*
- [`DATE_COMPONENTS_DO_NOT_USE()`](date_components_do_not_use().md) — A deprecated function. *(deprecated)*

### Initializers

- [`init(forEntityType:eventStore:)`](ekcalendar/init(forentitytype_eventstore_)~5d26c1.md)

## Relationships

### Inherits From

- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Calendars

- [`EKParticipant`](ekparticipant.md) — A class that represents person, group, or room invited to a calendar event.
