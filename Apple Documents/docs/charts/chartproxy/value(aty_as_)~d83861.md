---
title: "value(atY:as:)"
path: /documentation/charts/chartproxy/value(aty:as:)
url: https://developer.apple.com/documentation/charts/chartproxy/value(aty:as:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# value(atY:as:)

*Instance Method*

Returns the data value at the given y position, or `nil` if the position does not correspond to a valid Y value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func value<P>(atY position: CGFloat, as: P.Type = P.self) -> P? where P : Plottable
```

## Parameters

- `position`: The position at which to obtain the y data value. It should be relative to the plot.

## Return Value

The data value at the given position.
