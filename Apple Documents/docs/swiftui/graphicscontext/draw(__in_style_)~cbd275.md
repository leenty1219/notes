---
title: "draw(_:in:style:)"
path: /documentation/swiftui/graphicscontext/draw(_:in:style:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/draw(_:in:style:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# draw(_:in:style:)

*Instance Method*

Draws a resolved image into the context, using the specified rectangle as a layout frame.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func draw(_ image: GraphicsContext.ResolvedImage, in rect: CGRect, style: FillStyle = FillStyle())
```

## Parameters

- `image`: The [`GraphicsContext.ResolvedImage`](resolvedimage.md) to draw. Get a resolved image from an [`Image`](../image.md) by calling [`resolve(_:)`](resolve(__)-898z6~a55bd2.md). Alternatively, you can call [`draw(_:in:style:)`](draw(__in_style_)-blhz~588a4b.md) with an [`Image`](../image.md), and that method performs the resolution automatically.
- `rect`: The rectangle in the current user space to draw the image in.
- `style`: A fill style to use when rasterizing the image.

## Discussion

The current context state defines the full drawing operation. For example, the current transformation and clip shapes affect how SwiftUI draws the image.

## See Also

### Drawing images, text, and views

- [`draw(_:in:)`](draw(__in_)~38d64b.md) — Draws a resolved symbol into the context, using the specified rectangle as a layout frame.
- [`draw(_:at:anchor:)`](draw(__at_anchor_)~b3d4dc.md) — Draws a resolved image into the context, aligning an anchor within the image to a point in the context.
