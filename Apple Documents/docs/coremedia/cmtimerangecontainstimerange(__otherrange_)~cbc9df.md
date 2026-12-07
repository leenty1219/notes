---
title: "CMTimeRangeContainsTimeRange(_:otherRange:)"
path: /documentation/coremedia/cmtimerangecontainstimerange(_:otherrange:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangecontainstimerange(_:otherrange:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeContainsTimeRange(_:otherRange:)

*Function*

Returns a Boolean value that indicates whether a time range contains another time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeContainsTimeRange(_ range: CMTimeRange, otherRange: CMTimeRange) -> Bool
```

## Parameters

- `range`: The first time range to compare.
- `otherRange`: The second time range to test for inclusion.

## Return Value

[`true`](../swift/true.md) if `range1` contains `range2`; otherwise, [`false`](../swift/false.md).

## See Also

### Comparing Time Ranges

- [`CMTimeRangeEqual(_:_:)`](cmtimerangeequal(____)~f6868d.md) — Returns a Boolean value that indicates whether two time ranges are equal.
- [`CMTimeRangeContainsTime(_:time:)`](cmtimerangecontainstime(__time_)~2a4c56.md) — Returns a Boolean value that indicates whether a time range contains a time.
