---
title: "CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)"
path: /documentation/coremedia/cmtimemapdurationfromrangetorange(_:fromrange:torange:)
url: https://developer.apple.com/documentation/coremedia/cmtimemapdurationfromrangetorange(_:fromrange:torange:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)

*Function*

Translates a duration through a mapping from two time ranges.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMapDurationFromRangeToRange(_ dur: CMTime, fromRange: CMTimeRange, toRange: CMTimeRange) -> CMTime
```

## Parameters

- `dur`: The duration to translate.
- `fromRange`: The time range from which the function translates the duration.
- `toRange`: The time range to which the function maps the duration.

## Return Value

A time structure that represents the translated duration.

## Discussion

The function scales the duration in proportion to the ratio between the ranges’ durations:

```objc
result = dur*(toRange.duration/fromRange.duration)
```

If `dur` doesn’t have the epoch `0`, the function returns an invalid `CMTime`.

## See Also

### Utility Functions

- [`CMTimeClampToRange(_:range:)`](cmtimeclamptorange(__range_)~69788e.md) — Returns the nearest time value inside the time range.
- [`CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)`](cmtimemaptimefromrangetorange(__fromrange_torange_)~949d83.md) — Translates a time through a mapping from two time ranges.
- [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) — Returns a dictionary representation of a time range.
- [`CMTimeRangeCopyDescription(allocator:range:)`](cmtimerangecopydescription(allocator_range_)~f60976.md) — Returns a string with a description of a time range.
- [`CMTimeRangeShow(_:)`](cmtimerangeshow(__)~caca61.md) — Prints a description of the time range to standard error.
