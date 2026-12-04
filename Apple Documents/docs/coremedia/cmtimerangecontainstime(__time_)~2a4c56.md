---
title: "CMTimeRangeContainsTime(_:time:)"
path: /documentation/coremedia/cmtimerangecontainstime(_:time:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangecontainstime(_:time:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeContainsTime(_:time:)

*Function*

Returns a Boolean value that indicates whether a time range contains a time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeContainsTime(_ range: CMTimeRange, time: CMTime) -> Bool
```

## Parameters

- `range`: A time range.
- `time`: A time value to test for in the time range.

## Return Value

[`true`](../swift/true.md) if `range` contains the `time` value; otherwise, [`false`](../swift/false.md).

## See Also

### Comparing Time Ranges

- [`CMTimeRangeEqual(_:_:)`](cmtimerangeequal(____)~f6868d.md) — Returns a Boolean value that indicates whether two time ranges are equal.
- [`CMTimeRangeContainsTimeRange(_:otherRange:)`](cmtimerangecontainstimerange(__otherrange_)~cbc9df.md) — Returns a Boolean value that indicates whether a time range contains another time range.
