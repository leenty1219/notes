---
title: "containsTimeRange(_:)"
path: /documentation/coremedia/cmtimerange/containstimerange(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerange/containstimerange(_:)
kind: method
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# containsTimeRange(_:)

*Instance Method*

Returns a Boolean value that indicates whether the time range contains another time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func containsTimeRange(_ range: CMTimeRange) -> Bool
```

## Parameters

- `range`: The time range to test for inclusion.

## Return Value

[`true`](../../swift/true.md) if time range contains `range`; otherwise, [`false`](../../swift/false.md).

## See Also

### Finding Elements

- [`containsTime(_:)`](containstime(__)~cf23bf.md) — Returns a Boolean value that indicates whether the time range contains a time.
