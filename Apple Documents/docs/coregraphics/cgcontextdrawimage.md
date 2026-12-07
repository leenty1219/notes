---
title: "CGContextDrawImage"
path: /documentation/coregraphics/cgcontextdrawimage
url: https://developer.apple.com/documentation/coregraphics/cgcontextdrawimage
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextDrawImage

*Function*

Draws an image into a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextDrawImage(CGContextRef c, CGRect rect, CGImageRef image);
```

## Parameters

- `c`: The graphics context in which to draw the image.
- `rect`: The location and dimensions in user space of the bounding box in which to draw the image.
- `image`: The image to draw.

## Discussion

The image is scaled—disproportionately, if necessary—to fit the bounds specified by the `rect` parameter.

## See Also

### Drawing Images and PDF Content

- [`CGContextDrawTiledImage`](cgcontextdrawtiledimage.md) — Repeatedly draws an image, scaled to the provided rectangle, to fill the current clip region.
- [`drawPDFPage(_:)`](cgcontext/drawpdfpage(__)~3df88b.md) — Draws the content of a PDF page into the current graphics context.
- [`interpolationQuality`](cgcontext/interpolationquality.md) — Returns the current level of interpolation quality for a graphics context.
- [`CGContextSetInterpolationQuality`](cgcontextsetinterpolationquality.md) — Sets the level of interpolation quality for a graphics context.
- [`CGInterpolationQuality`](cginterpolationquality.md) — Levels of interpolation quality for rendering an image.
