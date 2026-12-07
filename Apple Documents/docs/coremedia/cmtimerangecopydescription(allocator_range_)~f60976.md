---
title: "CMTimeRangeCopyDescription(allocator:range:)"
path: /documentation/coremedia/cmtimerangecopydescription(allocator:range:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangecopydescription(allocator:range:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeCopyDescription(allocator:range:)

*Function*

Returns a string with a description of a time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeCopyDescription(allocator: CFAllocator?, range: CMTimeRange) -> CFString?
```

## Parameters

- `allocator`: The allocator the function uses when allocating memory for the description.
- `range`: The time range to describe.

## Return Value

A string description.

## Discussion

You use this from within `CFShow` on an object that contains `CMTimeRange` fields. It is also useful from other client debugging code.  The caller owns the `CFString` this function returns and is responsible for releasing it. Pass `kCFAllocatorDefault` to use the default allocator.

## See Also

### Utility Functions

- [`CMTimeClampToRange(_:range:)`](cmtimeclamptorange(__range_)~69788e.md) — Returns the nearest time value inside the time range.
- [`CMTimeMapDurationFromRangeToRange(_:fromRange:toRange:)`](cmtimemapdurationfromrangetorange(__fromrange_torange_)~72d316.md) — Translates a duration through a mapping from two time ranges.
- [`CMTimeMapTimeFromRangeToRange(_:fromRange:toRange:)`](cmtimemaptimefromrangetorange(__fromrange_torange_)~949d83.md) — Translates a time through a mapping from two time ranges.
- [`CMTimeRangeCopyAsDictionary(_:allocator:)`](cmtimerangecopyasdictionary(__allocator_)~0493ab.md) — Returns a dictionary representation of a time range.
- [`CMTimeRangeShow(_:)`](cmtimerangeshow(__)~caca61.md) — Prints a description of the time range to standard error.
