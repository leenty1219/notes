---
title: "init(preset:position:values:stroke:)"
path: /documentation/charts/axismarks/init(preset:position:values:stroke:)-8uk65
url: https://developer.apple.com/documentation/charts/axismarks/init(preset:position:values:stroke:)-8uk65
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(preset:position:values:stroke:)

*Initializer*

Creates axis markers with the given properties, will override default markers. Default content will be used for the axis markers.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(preset: AxisMarkPreset = .automatic, position: AxisMarkPosition = .automatic, values: AxisMarkValues = .automatic, stroke: StrokeStyle? = nil) where Content == Never
```

## Parameters

- `preset`: The preset of the axis markers.
- `position`: The position of the axis markers.
- `values`: The values of the axis markers.
- `stroke`: The stroke to use for grid lines and ticks.
