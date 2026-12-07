---
title: "drawPDFPage(_:)"
path: /documentation/coregraphics/cgcontext/drawpdfpage(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/drawpdfpage(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# drawPDFPage(_:)

*Instance Method*

Draws the content of a PDF page into the current graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func drawPDFPage(_ page: CGPDFPage)
```

## Parameters

- `page`: A Core Graphics PDF page.

## Discussion

This function works in conjunction with the [`CGPDFPage`](../cgpdfpage.md) type to draw individual PDF pages into a context.

## See Also

### Drawing Images and PDF Content

- [`draw(_:in:byTiling:)`](draw(__in_bytiling_)~7e6be9.md) — Draws an image in the specified area.
- [`interpolationQuality`](interpolationquality.md) — Returns the current level of interpolation quality for a graphics context.
- [`CGInterpolationQuality`](../cginterpolationquality.md) — Levels of interpolation quality for rendering an image.
