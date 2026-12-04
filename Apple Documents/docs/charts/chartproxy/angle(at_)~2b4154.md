---
title: "angle(at:)"
path: /documentation/charts/chartproxy/angle(at:)
url: https://developer.apple.com/documentation/charts/chartproxy/angle(at:)
kind: method
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# angle(at:)

*Instance Method*

Returns the angle relative to the plot area center, where the 12 o’clock position is interpreted as zero degrees, increasing clockwise.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func angle(at position: CGPoint) -> Angle
```

## Parameters

- `position`: The position at which to obtain the data value. It should be relative to the plot.

## Return Value

The angle relative to the plot area center.
