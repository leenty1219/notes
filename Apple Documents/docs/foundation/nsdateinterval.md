---
title: "NSDateInterval"
path: /documentation/foundation/nsdateinterval
url: https://developer.apple.com/documentation/foundation/nsdateinterval
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# NSDateInterval

*Class*

An object representing the span of time between a specific start date and end date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class NSDateInterval
```

## Overview

In Swift, this object bridges to [`DateInterval`](dateinterval.md); use [`NSDateInterval`](nsdateinterval.md) when you need reference semantics or other Foundation-specific behavior.

An `NSDateInterval` object represents a closed interval between two dates. The `NSDateInterval` class provides a programmatic interface for calculating the duration of a time interval and determining whether a date falls within it, as well as comparing date intervals and checking to see whether they intersect.

An `NSDateInterval` object consists of a [`startDate`](nsdateinterval/startdate.md) and an [`endDate`](nsdateinterval/enddate.md). The [`startDate`](nsdateinterval/startdate.md) and [`endDate`](nsdateinterval/enddate.md) of a date interval can be equal, in which case its [`duration`](nsdateinterval/duration.md) is `0`. However, [`endDate`](nsdateinterval/enddate.md) cannot occur earlier than [`startDate`](nsdateinterval/startdate.md).

You can use the [`DateIntervalFormatter`](dateintervalformatter.md) class to create string representations of `NSDateInterval` objects that are suitable for display in the current locale.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`DateInterval`](dateinterval.md) structure, which bridges to the `NSDateInterval` class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating Date Intervals

- [`init()`](nsdateinterval/init().md) — Initializes a date interval by setting the start and end date to the current date.
- [`init(start:duration:)`](nsdateinterval/init(start_duration_)~eb1e13.md) — Initializes a date interval with a given start date and duration.
- [`init(start:end:)`](nsdateinterval/init(start_end_)~b3fe15.md) — Initializes a date interval from a given start date and end date.
- [`init(coder:)`](nsdateinterval/init(coder_)~4dd5ba.md) — Returns a date interval initialized from data in the given unarchiver.

### Accessing Start Date, End Date, and Duration

- [`startDate`](nsdateinterval/startdate.md) — The start date of the date interval.
- [`endDate`](nsdateinterval/enddate.md) — The end date of the date interval.
- [`duration`](nsdateinterval/duration.md) — The duration of the date interval.

### Comparing Date Intervals

- [`compare(_:)`](nsdateinterval/compare(__)~fdc881.md) — Compares the receiver with the specified date interval.
- [`isEqual(to:)`](nsdateinterval/isequal(to_)~36f94a.md) — Indicates whether the receiver is equal to the specified date interval.

### Determining Intersections

- [`intersects(_:)`](nsdateinterval/intersects(__)~05159f.md) — Indicates whether the receiver intersects with the specified date interval.
- [`intersection(with:)`](nsdateinterval/intersection(with_)~a812fc.md) — Returns the intersection between the receiver and the specified date interval.

### Determining Whether a Date Occurs Within a Date Interval

- [`contains(_:)`](nsdateinterval/contains(__)~6f3567.md) — Indicates whether the receiver contains the specified date.

### Initializers

- [`init(startDate:duration:)`](nsdateinterval/init(startdate_duration_)~a5adab.md)
- [`init(startDate:endDate:)`](nsdateinterval/init(startdate_enddate_)~beea81.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
