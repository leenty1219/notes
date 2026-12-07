---
title: "containsTime(_:)"
path: /documentation/coremedia/cmtimerange/containstime(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerange/containstime(_:)
kind: method
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# containsTime(_:)

*Instance Method*

Returns a Boolean value that indicates whether the time range contains a time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func containsTime(_ time: CMTime) -> Bool
```

## Parameters

- `time`: A time value to test for in the time range.

## Return Value

[`true`](../../swift/true.md) if the time range contains the `time` value; otherwise, [`false`](../../swift/false.md).

## See Also

### Finding Elements

- [`containsTimeRange(_:)`](containstimerange(__)~639f71.md) — Returns a Boolean value that indicates whether the time range contains another time range.
