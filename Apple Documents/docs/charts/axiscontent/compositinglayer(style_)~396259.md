---
title: "compositingLayer(style:)"
path: /documentation/charts/axiscontent/compositinglayer(style:)
url: https://developer.apple.com/documentation/charts/axiscontent/compositinglayer(style:)
kind: method
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# compositingLayer(style:)

*Instance Method*

Creates a compositing layer for the axis content, and apply view modifiers to the compositing layer.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func compositingLayer<V>(@ViewBuilder style: (PlaceholderContentView<Self>) -> V) -> some AxisContent where V : View

```

## Parameters

- `style`: A closure that applies view modifiers to the compositing layer.
