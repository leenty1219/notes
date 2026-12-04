---
title: "plotAreaFrame"
path: /documentation/charts/chartproxy/plotareaframe
url: https://developer.apple.com/documentation/charts/chartproxy/plotareaframe
kind: property
module: Swift Charts
platforms: "iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS 1.0+, watchOS 9.0+ (deprecated 10.0)"
---

# plotAreaFrame

*Instance Property*

An anchor to the frame of the chart’s plot.

**Availability:** iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS 1.0+, watchOS 9.0+ (deprecated 10.0)

```swift
var plotAreaFrame: Anchor<CGRect> { get }
```

## Discussion

The plot is the area between the x and y axes, not including the axes themselves. If the chart is scrollable, the plot frame includes both visible and invisible portions of the plot.

A chart must exist in the context of the chart proxy. You can convert the anchor to a frame using a `GeometryProxy`.
