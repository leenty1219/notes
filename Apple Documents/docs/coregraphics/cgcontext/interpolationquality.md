---
title: "interpolationQuality"
path: /documentation/coregraphics/cgcontext/interpolationquality
url: https://developer.apple.com/documentation/coregraphics/cgcontext/interpolationquality
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# interpolationQuality

*Instance Property*

Returns the current level of interpolation quality for a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var interpolationQuality: CGInterpolationQuality { get set }
```

## Discussion

Interpolation quality is a graphics state parameter that provides a hint for the level of quality to use for image interpolation (for example, when scaling the image). Not all contexts support all interpolation quality levels.

## See Also

### Drawing Images and PDF Content

- [`draw(_:in:byTiling:)`](draw(__in_bytiling_)~7e6be9.md) — Draws an image in the specified area.
- [`drawPDFPage(_:)`](drawpdfpage(__)~3df88b.md) — Draws the content of a PDF page into the current graphics context.
- [`CGInterpolationQuality`](../cginterpolationquality.md) — Levels of interpolation quality for rendering an image.
