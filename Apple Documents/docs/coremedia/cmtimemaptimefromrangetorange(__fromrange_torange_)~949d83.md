---
title: "CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)"
path: /documentation/coremedia/cmtimemaptimefromrangetorange(_:fromrange:torange:)
url: https://developer.apple.com/documentation/coremedia/cmtimemaptimefromrangetorange(_:fromrange:torange:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)

*Function*

Translates a time through a mapping from two time ranges.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMapTimeFromRangeToRange(_ t: CMTime, fromRange: CMTimeRange, toRange: CMTimeRange) -> CMTime
```

## Parameters

- `t`: The time value to translate.
- `fromRange`: The time range from which the function translates the time range.
- `toRange`: The time range to which the function maps the time value.

## Return Value

A time structure that represents the translated time.

## Discussion

The start and end time of `fromRange` maps to the start and end time of `toRange` respectively. The function maps other times linearly using the formula:

```objc
result = (t-fromRange.start)*(toRange.duration/fromRange.duration)+toRange.start
```

If either `CMTimeRange` argument is empty, the function returns an invalid `CMTime`. If `t` doesn’t have the same epoch as `fromRange.start`, the function returns an invalid `CMTime`. If both `fromRange` and `toRange` have duration `kCMTimePositiveInfinity`, the function offsets `t` relative to the differences between their starts, but not scaled.

## See Also

### Utility Functions

- [`CMTimeClampToRange(_:range:)`](cmtimeclamptorange(__range_)~69788e.md) — Returns the nearest time value inside the time range.
- [`CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)`](cmtimemapdurationfromrangetorange(__fromrange_torange_)~72d316.md) — Translates a duration through a mapping from two time ranges.
- [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) — Returns a dictionary representation of a time range.
- [`CMTimeRangeCopyDescription(allocator:range:)`](cmtimerangecopydescription(allocator_range_)~f60976.md) — Returns a string with a description of a time range.
- [`CMTimeRangeShow(_:)`](cmtimerangeshow(__)~caca61.md) — Prints a description of the time range to standard error.
