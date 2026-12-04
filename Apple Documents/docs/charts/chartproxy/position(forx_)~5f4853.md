---
title: "position(forX:)"
path: /documentation/charts/chartproxy/position(forx:)
url: https://developer.apple.com/documentation/charts/chartproxy/position(forx:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# position(forX:)

*Instance Method*

Returns the x position for the given data value, or `nil` if the x scale is unavailable or if the data value is invalid. The returned position is relative to the plot.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func position<P>(forX value: P) -> CGFloat? where P : Plottable
```

## Parameters

- `value`: A data value.

## Return Value

The position corresponding to the data value.
