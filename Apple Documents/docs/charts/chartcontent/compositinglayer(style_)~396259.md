---
title: "compositingLayer(style:)"
path: /documentation/charts/chartcontent/compositinglayer(style:)
url: https://developer.apple.com/documentation/charts/chartcontent/compositinglayer(style:)
kind: method
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# compositingLayer(style:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
nonisolated func compositingLayer<V>(style: (PlaceholderContentView<Self>) -> V) -> some ChartContent where V : View

```

## See Also

### Layering chart content

- [`compositingLayer()`](compositinglayer().md)
- [`zIndex(_:)`](zindex(__)~c7ae4d.md) — Controls the display order of overlapping chart content.
