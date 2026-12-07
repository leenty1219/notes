---
title: "value(atX:as:)"
path: /documentation/charts/chartproxy/value(atx:as:)
url: https://developer.apple.com/documentation/charts/chartproxy/value(atx:as:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# value(atX:as:)

*Instance Method*

Returns the data value at the given x position, or `nil` if the position does not correspond to a valid X value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func value<P>(atX position: CGFloat, as: P.Type = P.self) -> P? where P : Plottable
```

## Parameters

- `position`: The position at which to obtain the x data value. It should be relative to the plot.

## Return Value

The data value at the given position.
