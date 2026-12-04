---
title: "EKObject"
path: /documentation/eventkit/ekobject
url: https://developer.apple.com/documentation/eventkit/ekobject
kind: class
module: EventKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 6.0+"
---

# EKObject

*Class*

An abstract superclass for all EventKit classes that have persistent instances.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 6.0+

```swift
class EKObject
```

## Overview

`EKObject` provides fine control when saving and restoring property settings. For example, you can find out if a persistent object was modified locally and whether it needs to be saved. If the object has changed in the event store since it was fetched, you can refresh the local copy by keeping local changes or by removing local changes. You can also roll back the object to the state when it was first fetched.

## Topics

### Saving and Restoring State

- [`hasChanges`](ekobject/haschanges.md) — Returns whether this object or any of the objects it contains has uncommitted changes.
- [`isNew`](ekobject/isnew.md) — A Boolean value that indicates whether this object has ever been saved.
- [`refresh()`](ekobject/refresh().md) — Merges changes to this object with the latest saved values.
- [`reset()`](ekobject/reset().md) — Returns this object to its saved state.
- [`rollback()`](ekobject/rollback().md) — Rolls back the property values of this object to its original state when it was first fetched.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`EKAlarm`](ekalarm.md) — A class that represents an alarm.
- [`EKCalendar`](ekcalendar.md) — A class that represents a calendar in EventKit.
- [`EKCalendarItem`](ekcalendaritem.md) — An abstract superclass for calendar events and reminders.
- [`EKParticipant`](ekparticipant.md) — A class that represents person, group, or room invited to a calendar event.
- [`EKRecurrenceRule`](ekrecurrencerule.md) — A class that describes the pattern for a recurring event.
- [`EKSource`](eksource.md) — An abstract superclass that represents the account a calendar belongs to.
- [`EKStructuredLocation`](ekstructuredlocation.md) — `A` class that specifies a geofence to activate the alarm of a calendar item.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Common objects

- [`EKCalendarItem`](ekcalendaritem.md) — An abstract superclass for calendar events and reminders.
- [`EKSource`](eksource.md) — An abstract superclass that represents the account a calendar belongs to.
