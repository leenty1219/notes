---
title: "plotAreaSize"
path: /documentation/charts/chartproxy/plotareasize
url: https://developer.apple.com/documentation/charts/chartproxy/plotareasize
kind: property
module: Swift Charts
platforms: "iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS 1.0+, watchOS 9.0+ (deprecated 10.0)"
---

# plotAreaSize

*Instance Property*

The size of the plot in the chart.

**Availability:** iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS 1.0+, watchOS 9.0+ (deprecated 10.0)

```swift
var plotAreaSize: CGSize { get }
```

## Discussion

The plot is the area between the x and y axes, not including the axes themselves.

A chart must exist in the context of the chart proxy.
