---
title: "EKRecurrenceEnd"
path: /documentation/eventkit/ekrecurrenceend
url: https://developer.apple.com/documentation/eventkit/ekrecurrenceend
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKRecurrenceEnd

*Class*

A class that defines the end of a recurrence rule.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKRecurrenceEnd
```

## Mentioned in

- [Creating a recurring event](creating-a-recurring-event.md)

## Overview

The `EKRecurrenceEnd` class defines the end of a recurrence rule defined by an [`EKRecurrenceRule`](ekrecurrencerule.md) object. The recurrence end can be specified by a date (date-based) or by a maximum count of occurrences (count-based). An event that is intended to continue indefinitely should have its `EKRecurrenceEnd` set to `nil`.

## Topics

### Creating a Recurrence End

- [`init(end:)`](ekrecurrenceend/init(end_)~cb8658.md) — Initializes and returns a date-based recurrence end with a given end date.
- [`init(occurrenceCount:)`](ekrecurrenceend/init(occurrencecount_)~9a0c9c.md) — Initializes and returns a count-based recurrence end with a given maximum occurrence count.

### Accessing Recurrence End Properties

- [`endDate`](ekrecurrenceend/enddate.md) — The end date of the recurrence end, or `nil` if the recurrence end is count-based.
- [`occurrenceCount`](ekrecurrenceend/occurrencecount.md) — The occurrence count of the recurrence end, or `0` if the recurrence end is date-based.

### Initializers

- [`init(coder:)`](ekrecurrenceend/init(coder_)~4dd5ba.md)
- [`init(endDate:)`](ekrecurrenceend/init(enddate_)~be8870.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Recurrence

- [Creating a recurring event](creating-a-recurring-event.md) — Set up an event or reminder that repeats.
- [`EKRecurrenceDayOfWeek`](ekrecurrencedayofweek.md) — A class that represents the day of the week.
- [`EKRecurrenceRule`](ekrecurrencerule.md) — A class that describes the pattern for a recurring event.
