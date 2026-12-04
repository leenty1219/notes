---
title: "CMTimeRangeShow(_:)"
path: /documentation/coremedia/cmtimerangeshow(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangeshow(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeShow(_:)

*Function*

Prints a description of the time range to standard error.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeShow(_ range: CMTimeRange)
```

## Parameters

- `range`: The time range to print.

## Discussion

This is most useful from within LLDB.

## See Also

### Utility Functions

- [`CMTimeClampToRange(_:range:)`](cmtimeclamptorange(__range_)~69788e.md) — Returns the nearest time value inside the time range.
- [`CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)`](cmtimemapdurationfromrangetorange(__fromrange_torange_)~72d316.md) — Translates a duration through a mapping from two time ranges.
- [`CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)`](cmtimemaptimefromrangetorange(__fromrange_torange_)~949d83.md) — Translates a time through a mapping from two time ranges.
- [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) — Returns a dictionary representation of a time range.
- [`CMTimeRangeCopyDescription(allocator:range:)`](cmtimerangecopydescription(allocator_range_)~f60976.md) — Returns a string with a description of a time range.
