---
title: "CMTime"
path: /documentation/coremedia/cmtime
url: https://developer.apple.com/documentation/coremedia/cmtime
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTime

*Structure*

A structure that represents time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMTime
```

## Overview

Core Media represents time as a rational value, with a time value as the numerator and timescale as the denominator. The structure can represent a specific numeric time in the media timeline, and can also represent nonnumeric values like invalid and indefinite times or positive and negative infinity.

## Topics

### Creating a Time

- [`init(value:timescale:)`](cmtime/init(value_timescale_)~83161c.md) — Creates a time with a value and timescale.
- [`init(value:timescale:flags:epoch:)`](cmtime/init(value_timescale_flags_epoch_)~e7cb4a.md) — Creates a time with a value, timescale, flags, and epoch.
- [`init(seconds:preferredTimescale:)`](cmtime/init(seconds_preferredtimescale_)~5e90dd.md) — Creates a time that represents number of seconds in a preferred timescale.
- [`init()`](cmtime/init().md) — Creates a time with an invalid value.

### Inspecting a Time

- [`seconds`](cmtime/seconds.md) — A representation of the time in seconds.
- [`hasBeenRounded`](cmtime/hasbeenrounded.md) — A Boolean value that indicates whether the system rounded the time.
- [`isValid`](cmtime/isvalid.md) — A Boolean value that indicates whether a time is valid.
- [`isNumeric`](cmtime/isnumeric.md) — A Boolean value that indicates whether a time is numeric.
- [`isIndefinite`](cmtime/isindefinite.md) — A Boolean value that indicates whether a time is indefinite.
- [`isPositiveInfinity`](cmtime/ispositiveinfinity.md) — A Boolean value that indicates whether a time represents positive infinity.
- [`isNegativeInfinity`](cmtime/isnegativeinfinity.md) — A Boolean value that indicates whether a time represents negative infinity.

### Performing Time Calcualtions

- [`+(_:_:)`](cmtime/+(____)~18b903.md) — Returns a new time that represents the sum of two times.
- [`-(_:_:)`](cmtime/-(____)~1104cb.md) — Returns a new time that represents the difference between two times.

### Changing the Timescale

- [`convertScale(_:method:)`](cmtime/convertscale(__method_)~af7b4a.md) — Converts the source time to a new timescale using the specified rounding method.
- [`CMTimeRoundingMethod`](cmtimeroundingmethod.md) — An enumeration of rounding methods to use when performing time calculations.

### Accessing Time Values

- [`value`](cmtime/value.md) — A time value that represents the numerator of a rational time.
- [`timescale`](cmtime/timescale.md) — A timescale that represents the denominator of a rational time.
- [`flags`](cmtime/flags.md) — The flags associated with a time.
- [`epoch`](cmtime/epoch.md) — The epoch of the time.

### Constants

- [`zero`](cmtime/zero.md) — A value that represents time zero.
- [`invalid`](cmtime/invalid.md) — A value that represents an invalid time.
- [`indefinite`](cmtime/indefinite.md) — A value that represents an indefinite time.
- [`negativeInfinity`](cmtime/negativeinfinity.md) — A value that represents negative infinity.
- [`positiveInfinity`](cmtime/positiveinfinity.md) — A value that represents positive infinity.

### Operators

- [`!=(_:_:)`](cmtime/!=(____)~9eeaf1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CMTimeValue`](cmtimevalue.md) — An integer time value.
- [`CMTimeScale`](cmtimescale.md) — An integer timescale.
- [`CMTimeEpoch`](cmtimeepoch.md) — An epoch for a time.
- [`CMTimeFlags`](cmtimeflags.md) — A structure that defines the flags for a time value.
