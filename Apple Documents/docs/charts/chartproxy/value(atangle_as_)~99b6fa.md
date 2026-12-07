---
title: "value(atAngle:as:)"
path: /documentation/charts/chartproxy/value(atangle:as:)
url: https://developer.apple.com/documentation/charts/chartproxy/value(atangle:as:)
kind: method
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# value(atAngle:as:)

*Instance Method*

Returns the data value at the given angle, or `nil` if the angle does not correspond to a valid data value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func value<P>(atAngle angle: Angle, as: P.Type = P.self) -> P? where P : Plottable
```

## Parameters

- `angle`: The angle, relative to the plot center, where the 12 o’clock position is interpreted as zero degrees, increasing clockwise.

## Return Value

The data value at the given position.
