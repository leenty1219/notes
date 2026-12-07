---
title: "CMTimeRangeEqual(_:_:)"
path: /documentation/coremedia/cmtimerangeequal(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangeequal(_:_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeEqual(_:_:)

*Function*

Returns a Boolean value that indicates whether two time ranges are equal.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeEqual(_ range1: CMTimeRange, _ range2: CMTimeRange) -> Bool
```

## Parameters

- `range1`: The first time range to compare.
- `range2`: The second time range to compare.

## Return Value

[`true`](../swift/true.md) if the two time ranges are equal; otherwise, [`false`](../swift/false.md).

## See Also

### Comparing Time Ranges

- [`CMTimeRangeContainsTime(_:time:)`](cmtimerangecontainstime(__time_)~2a4c56.md) — Returns a Boolean value that indicates whether a time range contains a time.
- [`CMTimeRangeContainsTimeRange(_:otherRange:)`](cmtimerangecontainstimerange(__otherrange_)~cbc9df.md) — Returns a Boolean value that indicates whether a time range contains another time range.
