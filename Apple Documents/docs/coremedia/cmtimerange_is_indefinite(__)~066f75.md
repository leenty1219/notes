---
title: "CMTIMERANGE_IS_INDEFINITE(_:)"
path: /documentation/coremedia/cmtimerange_is_indefinite(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerange_is_indefinite(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTIMERANGE_IS_INDEFINITE(_:)

*Function*

Returns a Boolean value that indicates whether a time range is indefinite.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTIMERANGE_IS_INDEFINITE(_ range: CMTimeRange) -> Bool
```

## Parameters

- `range`: A time range.

## Return Value

[`true`](../swift/true.md) if `range` is indefinite; otherwise, [`false`](../swift/false.md).

## See Also

### Inspecting Time Ranges

- [`CMTIMERANGE_IS_EMPTY(_:)`](cmtimerange_is_empty(__)~ab9d8d.md) — Returns a Boolean value that indicates whether a time range has a duration of zero.
- [`CMTIMERANGE_IS_INVALID(_:)`](cmtimerange_is_invalid(__)~017483.md) — Returns a Boolean value that indicates whether a time range is invalid.
- [`CMTIMERANGE_IS_VALID(_:)`](cmtimerange_is_valid(__)~611c70.md) — Returns a Boolean value that indicates whether a time range is valid.
- [`CMTimeRangeGetEnd(_:)`](cmtimerangegetend(__)~70ab3c.md) — Returns a time value that represents the end of a time range.
- [`CMTimeRangeGetIntersection(_:otherRange:)`](cmtimerangegetintersection(__otherrange_)~ba017d.md) — Returns a new time range with the time elements that are common between the input.
- [`CMTimeRangeGetUnion(_:otherRange:)`](cmtimerangegetunion(__otherrange_)~7fd21b.md) — Returns a new time range with the time elements of the input.
