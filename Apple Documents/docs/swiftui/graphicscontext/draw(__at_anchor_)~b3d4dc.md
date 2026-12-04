---
title: "draw(_:at:anchor:)"
path: /documentation/swiftui/graphicscontext/draw(_:at:anchor:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/draw(_:at:anchor:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# draw(_:at:anchor:)

*Instance Method*

Draws a resolved image into the context, aligning an anchor within the image to a point in the context.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func draw(_ image: GraphicsContext.ResolvedImage, at point: CGPoint, anchor: UnitPoint = .center)
```

## Parameters

- `image`: The [`GraphicsContext.ResolvedImage`](resolvedimage.md) to draw. Get a resolved image from an [`Image`](../image.md) by calling [`resolve(_:)`](resolve(__)-898z6~a55bd2.md). Alternatively, you can call [`draw(_:at:anchor:)`](draw(__at_anchor_)-7l217~453aca.md) with an [`Image`](../image.md), and that method performs the resolution automatically.
- `point`: A point within the rectangle of the resolved image to anchor to a point in the context.
- `anchor`: A [`UnitPoint`](../unitpoint.md) within the context to align the image with. The default is [`center`](../unitpoint/center.md).

## Discussion

The current context state defines the full drawing operation. For example, the current transformation and clip shapes affect how SwiftUI draws the image.

## See Also

### Drawing images, text, and views

- [`draw(_:in:)`](draw(__in_)~38d64b.md) — Draws a resolved symbol into the context, using the specified rectangle as a layout frame.
- [`draw(_:in:style:)`](draw(__in_style_)~cbd275.md) — Draws a resolved image into the context, using the specified rectangle as a layout frame.
