---
title: "CMTIMERANGE_IS_INDEFINITE"
path: /documentation/coremedia/cmtimerange_is_indefinite
url: https://developer.apple.com/documentation/coremedia/cmtimerange_is_indefinite
kind: macro
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CMTIMERANGE_IS_INDEFINITE

*Macro*

Returns a Boolean value that indicates whether a time range is indefinite.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CMTIMERANGE_IS_INDEFINITE(range)
```

## Parameters

- `range`: The time range to be tested for finiteness.

## Return Value

`true` if `range` is indefinite; otherwise, `false`.

## Discussion

An indefinite time range has either an indefinite start or an indefinite duration, or both.

## See Also

### Inspecting Time Ranges

- [`CMTIMERANGE_IS_EMPTY`](cmtimerange_is_empty.md) — Returns a Boolean value that indicates whether a time range has a duration of zero.
- [`CMTIMERANGE_IS_INVALID`](cmtimerange_is_invalid.md) — Returns a Boolean value that indicates whether a time range is invalid.
- [`CMTIMERANGE_IS_VALID`](cmtimerange_is_valid.md) — Returns a Boolean value that indicates whether a time range is valid.
- [`CMTimeRangeGetEnd(_:)`](cmtimerangegetend(__)~70ab3c.md) — Returns a time value that represents the end of a time range.
- [`CMTimeRangeGetIntersection(_:otherRange:)`](cmtimerangegetintersection(__otherrange_)~ba017d.md) — Returns a new time range with the time elements that are common between the input.
- [`CMTimeRangeGetUnion(_:otherRange:)`](cmtimerangegetunion(__otherrange_)~7fd21b.md) — Returns a new time range with the time elements of the input.
