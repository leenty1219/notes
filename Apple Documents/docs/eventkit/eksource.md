---
title: "EKSource"
path: /documentation/eventkit/eksource
url: https://developer.apple.com/documentation/eventkit/eksource
kind: class
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKSource

*Class*

An abstract superclass that represents the account a calendar belongs to.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKSource
```

## Overview

You do not create instances of this class; instead, you retrieve `EKSource` objects from an [`EKEventStore`](ekeventstore.md) object. Use the sources property to get all the `EKSource` objects for an event store, and use the methods in this class to access properties of the source object.

## Topics

### Accessing Source Properties

- [`EKSourceType`](eksourcetype.md) — The type of source object.
- [`sourceIdentifier`](eksource/sourceidentifier.md) — A unique identifier for the source object.
- [`sourceType`](eksource/sourcetype.md) — The type of this source object.
- [`title`](eksource/title.md) — The name of this source object.

### Accessing Calendars

- [`calendars(for:)`](eksource/calendars(for_)~9c736f.md) — Returns the calendars that belong to this source object that support a particular entity type.
- [`calendars`](eksource/calendars.md) — The calendars that belong to this source object. *(deprecated)*

### Entity Type

- [`EKEntityType`](ekentitytype.md) — The type of entities allowed for a source.

### Instance Properties

- [`isDelegate`](eksource/isdelegate.md)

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

### Common objects

- [`EKCalendarItem`](ekcalendaritem.md) — An abstract superclass for calendar events and reminders.
- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.
