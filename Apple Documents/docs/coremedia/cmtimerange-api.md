---
title: "CMTimeRange"
path: /documentation/coremedia/cmtimerange-api
url: https://developer.apple.com/documentation/coremedia/cmtimerange-api
kind: collectionGroup
module: Core Media
---

# CMTimeRange

*API Collection*

A structure that represents a range of time.

## Overview

This document describes the API for creating and manipulating `CMTimeRange` structures.

The system represents a `CMTimeRange` as a non-opaque, mutable structure by using two [`CMTime`](cmtime.md) values that specify the start time and duration of the range. A time range doesn’t include the end time because you calculate it by adding the duration to the start time.

```objc
// An expression that evaluates to false.
CMTimeRangeContainsTime(range, CMTimeRangeGetEnd(range))
```

Convert `CMTimeRanges` to and from `CFDictionaries` (see [`CFDictionary`](../corefoundation/cfdictionary.md)) using [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) and [`CMTimeRangeMakeFromDictionary(_:)`](cmtimerangemakefromdictionary(__)~c688a3.md) to use in annotations and various Core Foundation containers.

The epoch in a `CMTime` that represents a duration must be `0`, and the value must be nonnegative. The epoch in a `CMTime` that represents a timestamp can be nonzero, but functions (such as [`CMTimeRangeGetUnion(_:otherRange:)`](cmtimerangegetunion(__otherrange_)~7fd21b.md)) can only perform operations on ranges whose start fields have the same epoch. `CMTimeRanges` can’t span different epochs.

For information about additional functions for managing dates and times, see [Time Utilities](../corefoundation/time-utilities.md).

## Topics

### Creating Time Ranges

- [`CMTimeRangeMake(start:duration:)`](cmtimerangemake(start_duration_)~833c57.md) — Creates a valid time range with a start time and duration.
- [`CMTimeRangeMakeFromDictionary(_:)`](cmtimerangemakefromdictionary(__)~c688a3.md) — Creates a time range from a dictionary representation of its fields.
- [`CMTimeRangeFromTimeToTime(start:end:)`](cmtimerangefromtimetotime(start_end_)~93bcf4.md) — Creates a valid time range from a start and end time.

### Comparing Time Ranges

- [`CMTimeRangeEqual(_:_:)`](cmtimerangeequal(____)~f6868d.md) — Returns a Boolean value that indicates whether two time ranges are equal.
- [`CMTimeRangeContainsTime(_:time:)`](cmtimerangecontainstime(__time_)~2a4c56.md) — Returns a Boolean value that indicates whether a time range contains a time.
- [`CMTimeRangeContainsTimeRange(_:otherRange:)`](cmtimerangecontainstimerange(__otherrange_)~cbc9df.md) — Returns a Boolean value that indicates whether a time range contains another time range.

### Inspecting Time Ranges

- [`CMTIMERANGE_IS_EMPTY(_:)`](cmtimerange_is_empty(__)~ab9d8d.md) — Returns a Boolean value that indicates whether a time range has a duration of zero.
- [`CMTIMERANGE_IS_INDEFINITE(_:)`](cmtimerange_is_indefinite(__)~066f75.md) — Returns a Boolean value that indicates whether a time range is indefinite.
- [`CMTIMERANGE_IS_INVALID(_:)`](cmtimerange_is_invalid(__)~017483.md) — Returns a Boolean value that indicates whether a time range is invalid.
- [`CMTIMERANGE_IS_VALID(_:)`](cmtimerange_is_valid(__)~611c70.md) — Returns a Boolean value that indicates whether a time range is valid.
- [`CMTimeRangeGetEnd(_:)`](cmtimerangegetend(__)~70ab3c.md) — Returns a time value that represents the end of a time range.
- [`CMTimeRangeGetIntersection(_:otherRange:)`](cmtimerangegetintersection(__otherrange_)~ba017d.md) — Returns a new time range with the time elements that are common between the input.
- [`CMTimeRangeGetUnion(_:otherRange:)`](cmtimerangegetunion(__otherrange_)~7fd21b.md) — Returns a new time range with the time elements of the input.

### Utility Functions

- [`CMTimeClampToRange(_:range:)`](cmtimeclamptorange(__range_)~69788e.md) — Returns the nearest time value inside the time range.
- [`CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)`](cmtimemapdurationfromrangetorange(__fromrange_torange_)~72d316.md) — Translates a duration through a mapping from two time ranges.
- [`CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)`](cmtimemaptimefromrangetorange(__fromrange_torange_)~949d83.md) — Translates a time through a mapping from two time ranges.
- [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) — Returns a dictionary representation of a time range.
- [`CMTimeRangeCopyDescription(allocator:range:)`](cmtimerangecopydescription(allocator_range_)~f60976.md) — Returns a string with a description of a time range.
- [`CMTimeRangeShow(_:)`](cmtimerangeshow(__)~caca61.md) — Prints a description of the time range to standard error.

### Data Types

- [`CMTimeRange`](cmtimerange.md) — A structure that represents a time range.

### Constants

- [Dictionary Keys](cmtimerange-dictionary-keys.md) — Keys to use when working with dictionary representations of a time range.
- [Pre-Specified Time Ranges](pre-specified-time-ranges.md) — Constants that specify zero and invalid time ranges.

## See Also

### Time Representation

- [CMTime](cmtime-api.md) — A structure that represents time.
- [CMTimeMapping](cmtimemapping-api.md) — A structure that maps a segment of a source time range to a target time range.
