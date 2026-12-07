---
title: "CMTime"
path: /documentation/coremedia/cmtime-api
url: https://developer.apple.com/documentation/coremedia/cmtime-api
kind: collectionGroup
module: Core Media
---

# CMTime

*API Collection*

A structure that represents time.

## Overview

Core Media represents time as a rational value, with a time value as the numerator and timescale as the denominator. The structure can represent a specific numeric time in the media timeline, and can also represent nonnumeric values like invalid and indefinite times or positive and negative infinity.

## Topics

### Creating a Time

- [`CMTimeMake(value:timescale:)`](cmtimemake(value_timescale_)~2175f3.md) — Creates a time with a value and timescale.
- [`CMTimeMakeWithEpoch(value:timescale:epoch:)`](cmtimemakewithepoch(value_timescale_epoch_)~9a9423.md) — Creates a time with a value, timescale, and epoch.
- [`CMTimeMakeWithSeconds(_:preferredTimescale:)`](cmtimemakewithseconds(__preferredtimescale_)~bd7647.md) — Creates a time that represents a number of seconds in a preferred timescale.
- [`CMTimeMakeFromDictionary(_:)`](cmtimemakefromdictionary(__)~b1f8fb.md) — Creates a time from a dictionary representation of its fields.

### Inspecting a Time

- [`CMTimeGetSeconds(_:)`](cmtimegetseconds(__)~6d0f73.md) — Returns a representation of the time in seconds.
- [`CMTimeAbsoluteValue(_:)`](cmtimeabsolutevalue(__)~7f3622.md) — Returns the absolute value of a time.
- [`CMTIME_IS_VALID(_:)`](cmtime_is_valid(__)~45ef57.md) — Returns a Boolean value that indicates whether a given time is valid.
- [`CMTIME_IS_INVALID(_:)`](cmtime_is_invalid(__)~449df4.md) — Returns a Boolean value that indicates whether a given time is invalid.
- [`CMTIME_IS_POSITIVEINFINITY(_:)`](cmtime_is_positiveinfinity(__)~1eb6af.md) — Returns a Boolean value that indicates whether a given time is positive infinity.
- [`CMTIME_IS_NEGATIVEINFINITY(_:)`](cmtime_is_negativeinfinity(__)~2b9f17.md) — Returns a Boolean value that indicates whether a given time is negative infinity.
- [`CMTIME_IS_INDEFINITE(_:)`](cmtime_is_indefinite(__)~98a315.md) — Returns a Boolean value that indicates whether a given time is indefinite.
- [`CMTIME_IS_NUMERIC(_:)`](cmtime_is_numeric(__)~698113.md) — Returns a Boolean value that indicates whether a given time is numeric.
- [`CMTIME_HAS_BEEN_ROUNDED(_:)`](cmtime_has_been_rounded(__)~4b98d0.md) — Returns a Boolean value that indicates whether the system rounded the time value.

### Performing Time Calculations

- [`CMTimeAdd(_:_:)`](cmtimeadd(____)~af2bf3.md) — Returns the sum of two times.
- [`CMTimeSubtract(_:_:)`](cmtimesubtract(____)~090d5e.md) — Returns the difference between two times.
- [`CMTimeMultiply(_:multiplier:)`](cmtimemultiply(__multiplier_)~664bb1.md) — Returns the result of multiplying a time by an integer multiplier.
- [`CMTimeMultiplyByFloat64(_:multiplier:)`](cmtimemultiplybyfloat64(__multiplier_)~71e9e2.md) — Returns the result of multiplying a time by a floating-point multiplier.
- [`CMTimeMultiplyByRatio(_:multiplier:divisor:)`](cmtimemultiplybyratio(__multiplier_divisor_)~595629.md) — Returns the result of multiplying a time by an integer multiplier, and then dividing the result by the divisor.

### Changing the Timescale

- [`CMTimeConvertScale(_:timescale:method:)`](cmtimeconvertscale(__timescale_method_)~879898.md) — Converts the source time to a new timescale using the specified rounding method.
- [`CMTimeRoundingMethod`](cmtimeroundingmethod.md) — An enumeration of rounding methods to use when performing time calculations.

### Comparing Times

- [`CMTimeCompare(_:_:)`](cmtimecompare(____)~5d9fa5.md) — Returns the numerical relationship of two times.
- [`CMTimeMaximum(_:_:)`](cmtimemaximum(____)~0a3a23.md) — Returns the greater of two time values.
- [`CMTimeMinimum(_:_:)`](cmtimeminimum(____)~15c999.md) — Returns the lesser of two time values.

### Representing Times

- [`CMTimeShow(_:)`](cmtimeshow(__)~c4d2e7.md) — Prints a description of the time to the console.
- [`CMTimeCopyDescription(allocator:time:)`](cmtimecopydescription(allocator_time_)~589fc5.md) — Creates a string representation of the time.
- [`CMTimeCopyAsDictionary(_:allocator:)`](cmtimecopyasdictionary(__allocator_)~b9ce1c.md) — Creates a dictionary representation of the time.

### Data Types

- [`CMTime`](cmtime.md) — A structure that represents time.
- [`CMTimeValue`](cmtimevalue.md) — An integer time value.
- [`CMTimeScale`](cmtimescale.md) — An integer timescale.
- [`CMTimeEpoch`](cmtimeepoch.md) — An epoch for a time.
- [`CMTimeFlags`](cmtimeflags.md) — A structure that defines the flags for a time value.

### Constants

- [Time](cmtime-time.md) — Defined time values.
- [Timescale](cmtime-timescale.md) — Defined timescale values.
- [Dictionary Keys](cmtime-dictionary-keys.md) — Keys to use when working with dictionary representations of time.

## See Also

### Time Representation

- [CMTimeRange](cmtimerange-api.md) — A structure that represents a range of time.
- [CMTimeMapping](cmtimemapping-api.md) — A structure that maps a segment of a source time range to a target time range.
