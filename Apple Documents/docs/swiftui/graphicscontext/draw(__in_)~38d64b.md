---
title: "draw(_:in:)"
path: /documentation/swiftui/graphicscontext/draw(_:in:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/draw(_:in:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# draw(_:in:)

*Instance Method*

Draws a resolved symbol into the context, using the specified rectangle as a layout frame.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func draw(_ symbol: GraphicsContext.ResolvedSymbol, in rect: CGRect)
```

## Parameters

- `symbol`: The [`GraphicsContext.ResolvedSymbol`](resolvedsymbol.md) to draw. Get a resolved symbol by calling [`resolveSymbol(id:)`](resolvesymbol(id_)~8b1315.md) with the identifier that you use to tag the corresponding child view during [`Canvas`](../canvas.md) initialization.
- `rect`: The rectangle in the current user space to draw the symbol in.

## Discussion

The current context state defines the full drawing operation. For example, the current transformation and clip shapes affect how SwiftUI draws the symbol.

## See Also

### Drawing images, text, and views

- [`draw(_:in:style:)`](draw(__in_style_)~cbd275.md) — Draws a resolved image into the context, using the specified rectangle as a layout frame.
- [`draw(_:at:anchor:)`](draw(__at_anchor_)~b3d4dc.md) — Draws a resolved image into the context, aligning an anchor within the image to a point in the context.
