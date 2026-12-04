---
title: "setRenderingIntent(_:)"
path: /documentation/coregraphics/cgcontext/setrenderingintent(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setrenderingintent(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setRenderingIntent(_:)

*Instance Method*

Sets the rendering intent in the current graphics state.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setRenderingIntent(_ intent: CGColorRenderingIntent)
```

## Parameters

- `intent`: A rendering intent constant—[`CGColorRenderingIntent.defaultIntent`](../cgcolorrenderingintent/defaultintent.md), [`CGColorRenderingIntent.absoluteColorimetric`](../cgcolorrenderingintent/absolutecolorimetric.md), [`CGColorRenderingIntent.relativeColorimetric`](../cgcolorrenderingintent/relativecolorimetric.md), [`CGColorRenderingIntent.perceptual`](../cgcolorrenderingintent/perceptual.md), or [`CGColorRenderingIntent.saturation`](../cgcolorrenderingintent/saturation.md). For a discussion of these constants, see [`CGColorSpace`](../cgcolorspace.md).

## Discussion

The rendering intent specifies how to handle colors that are not located within the gamut of the destination color space of a graphics context. If you do not explicitly set the rendering intent, Core Graphics uses perceptual rendering intent when drawing sampled images and relative colorimetric rendering intent for all other drawing.

## See Also

### Managing a Graphics Context

- [`flush()`](flush().md) — Forces all pending drawing operations in a window context to be rendered immediately to the destination device.
- [`synchronize()`](synchronize().md) — Marks a window context for update.
- [`setBlendMode(_:)`](setblendmode(__)~634c56.md) — Sets how sample values are composited by a graphics context.
- [`CGBlendMode`](../cgblendmode.md) — Compositing operations for images.
