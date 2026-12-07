---
title: "zIndex(_:)"
path: /documentation/charts/chartcontent/zindex(_:)
url: https://developer.apple.com/documentation/charts/chartcontent/zindex(_:)
kind: method
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# zIndex(_:)

*Instance Method*

Controls the display order of overlapping chart content.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
nonisolated func zIndex(_ value: Double) -> some ChartContent

```

## Parameters

- `value`: A relative front-to-back ordering for this view; the default is `0`.

## See Also

### Layering chart content

- [`compositingLayer()`](compositinglayer().md)
- [`compositingLayer(style:)`](compositinglayer(style_)~396259.md)
