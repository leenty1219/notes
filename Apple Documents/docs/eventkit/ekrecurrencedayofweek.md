---
title: "EKRecurrenceDayOfWeek"
path: /documentation/eventkit/ekrecurrencedayofweek
url: https://developer.apple.com/documentation/eventkit/ekrecurrencedayofweek
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKRecurrenceDayOfWeek

*Class*

A class that represents the day of the week.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKRecurrenceDayOfWeek
```

## Mentioned in

- [Creating a recurring event](creating-a-recurring-event.md)

## Overview

The `EKRecurrenceDayOfWeek` class represents a day of the week for use with an [`EKRecurrenceRule`](ekrecurrencerule.md) object.

A day of the week can optionally have a week number, indicating a specific day in the recurrence rule’s frequency. For example, a day of the week with a day value of Tuesday and a week number of 2 would represent the second Tuesday of every month in a monthly recurrence rule, and the second Tuesday of every year in a yearly recurrence rule. A day of the week with a week number of 0 ignores its week number.

## Topics

### Creating a Day of the Week

- [`EKWeekday`](ekweekday.md) — The day of the week.
- [`init(_:)`](ekrecurrencedayofweek/init(__)~00a2b9.md) — Creates and returns a day of the week with a given day.
- [`init(_:weekNumber:)`](ekrecurrencedayofweek/init(__weeknumber_)~7bc121.md) — Creates and returns an autoreleased day of the week with a given day and week number.
- [`init(dayOfTheWeek:weekNumber:)`](ekrecurrencedayofweek/init(dayoftheweek_weeknumber_)~2bda00.md) — Initializes and returns a day of the week with a given day and week number.

### Accessing Properties of a Day of the Week

- [`dayOfTheWeek`](ekrecurrencedayofweek/dayoftheweek.md) — The day of the week.
- [`weekNumber`](ekrecurrencedayofweek/weeknumber.md) — The week number of the day of the week.

### Initializers

- [`init(coder:)`](ekrecurrencedayofweek/init(coder_)~4dd5ba.md)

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
- [`EKRecurrenceEnd`](ekrecurrenceend.md) — A class that defines the end of a recurrence rule.
- [`EKRecurrenceRule`](ekrecurrencerule.md) — A class that describes the pattern for a recurring event.
