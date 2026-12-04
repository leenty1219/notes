---
title: "draw(_:in:byTiling:)"
path: /documentation/coregraphics/cgcontext/draw(_:in:bytiling:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/draw(_:in:bytiling:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# draw(_:in:byTiling:)

*Instance Method*

Draws an image in the specified area.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func draw(_ image: CGImage, in rect: CGRect, byTiling: Bool = false)
```

## Parameters

- `image`: The image to draw.
- `rect`: The rectangle, in user space coordinates, in which to draw the image.
- `byTiling`: If [`true`](../../swift/true.md), this method fills the context’s entire clipping region by tiling many copies of the image, and the `rect` parameter defines the origin and size of the tiling pattern.

  If [`false`](../../swift/false.md) (the default), this method draws a single copy of the image in the area defined by the `rect` parameter.

## Discussion

This method scales the image (disproportionately, if necessary) to fit the bounds specified by the `rect` parameter.When the `byTiling` parameter is [`true`](../../swift/true.md), the image is tiled in user space—thus, unlike when drawing with patterns, the current transformation (see the [`ctm`](ctm.md) property) affects the final result.

## See Also

### Drawing Images and PDF Content

- [`drawPDFPage(_:)`](drawpdfpage(__)~3df88b.md) — Draws the content of a PDF page into the current graphics context.
- [`interpolationQuality`](interpolationquality.md) — Returns the current level of interpolation quality for a graphics context.
- [`CGInterpolationQuality`](../cginterpolationquality.md) — Levels of interpolation quality for rendering an image.
