---
title: "CMTimeClampToRange(_:range:)"
path: /documentation/coremedia/cmtimeclamptorange(_:range:)
url: https://developer.apple.com/documentation/coremedia/cmtimeclamptorange(_:range:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeClampToRange(_:range:)

*Function*

Returns the nearest time value inside the time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeClampToRange(_ time: CMTime, range: CMTimeRange) -> CMTime
```

## Parameters

- `time`: The time to clamp.
- `range`: The time range to examine.

## Return Value

A time structure inside the time range.

## Discussion

The function returns the times inside the range you specify unmodified. Times before the start and after the end time of the time range return the start and end time of the range. If the `CMTimeRange` argument is empty, this function returns an invalid `CMTime`. If the given `CMTime` is invalid, the function returns an invalid `CMTime`.

## See Also

### Utility Functions

- [`CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)`](cmtimemapdurationfromrangetorange(__fromrange_torange_)~72d316.md) — Translates a duration through a mapping from two time ranges.
- [`CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)`](cmtimemaptimefromrangetorange(__fromrange_torange_)~949d83.md) — Translates a time through a mapping from two time ranges.
- [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) — Returns a dictionary representation of a time range.
- [`CMTimeRangeCopyDescription(allocator:range:)`](cmtimerangecopydescription(allocator_range_)~f60976.md) — Returns a string with a description of a time range.
- [`CMTimeRangeShow(_:)`](cmtimerangeshow(__)~caca61.md) — Prints a description of the time range to standard error.
