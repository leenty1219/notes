---
title: "CMTimeRangeGetUnion(_:otherRange:)"
path: /documentation/coremedia/cmtimerangegetunion(_:otherrange:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangegetunion(_:otherrange:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeGetUnion(_:otherRange:)

*Function*

Returns a new time range with the time elements of the input.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeGetUnion(_ range: CMTimeRange, otherRange: CMTimeRange) -> CMTimeRange
```

## Parameters

- `range`: The first time range.
- `otherRange`: The second time range.

## Return Value

A time range with the unique time elements of the input.

## Discussion

The return value contains the smallest range that includes all times that are in either range.

## See Also

### Inspecting Time Ranges

- [`CMTIMERANGE_IS_EMPTY(_:)`](cmtimerange_is_empty(__)~ab9d8d.md) — Returns a Boolean value that indicates whether a time range has a duration of zero.
- [`CMTIMERANGE_IS_INDEFINITE(_:)`](cmtimerange_is_indefinite(__)~066f75.md) — Returns a Boolean value that indicates whether a time range is indefinite.
- [`CMTIMERANGE_IS_INVALID(_:)`](cmtimerange_is_invalid(__)~017483.md) — Returns a Boolean value that indicates whether a time range is invalid.
- [`CMTIMERANGE_IS_VALID(_:)`](cmtimerange_is_valid(__)~611c70.md) — Returns a Boolean value that indicates whether a time range is valid.
- [`CMTimeRangeGetEnd(_:)`](cmtimerangegetend(__)~70ab3c.md) — Returns a time value that represents the end of a time range.
- [`CMTimeRangeGetIntersection(_:otherRange:)`](cmtimerangegetintersection(__otherrange_)~ba017d.md) — Returns a new time range with the time elements that are common between the input.
