---
title: "kCVImageBufferDisplayMaskRectangle_RectangleLeftKey"
path: /documentation/corevideo/kcvimagebufferdisplaymaskrectangle_rectangleleftkey
url: https://developer.apple.com/documentation/corevideo/kcvimagebufferdisplaymaskrectangle_rectangleleftkey
kind: var
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# kCVImageBufferDisplayMaskRectangle_RectangleLeftKey

*Global Variable*

Specifies the horizontal pixel offset of the rectangle from the left of the bounding raster.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
let kCVImageBufferDisplayMaskRectangle_RectangleLeftKey: CFString
```

## Discussion

The left offset value is a [`CFNumber`](../corefoundation/cfnumber.md) of an unsigned 16-bit integer that’s less than the reference raster width value.

## See Also

### Constants

- [`kCVImageBufferDisplayMaskRectangle_LeftEdgePointsKey`](kcvimagebufferdisplaymaskrectangle_leftedgepointskey.md) — Specifies inset points on the left vertical edge of the rectangle.
- [`kCVImageBufferDisplayMaskRectangle_RectangleHeightKey`](kcvimagebufferdisplaymaskrectangle_rectangleheightkey.md) — Specifies the height of the rectangle starting at the rectangle’s top offset toward the rectangle’s bottom edge.
- [`kCVImageBufferDisplayMaskRectangle_RectangleTopKey`](kcvimagebufferdisplaymaskrectangle_rectangletopkey.md) — Specifies the vertical pixel offset of the rectangle from the top of the bounding raster.
- [`kCVImageBufferDisplayMaskRectangle_RectangleWidthKey`](kcvimagebufferdisplaymaskrectangle_rectanglewidthkey.md) — Specifies the width of the rectangle starting at the rectangle’s left offset toward the rectangle’s right edge.
- [`kCVImageBufferDisplayMaskRectangle_ReferenceRasterHeightKey`](kcvimagebufferdisplaymaskrectangle_referencerasterheightkey.md) — Specifies the height in pixels of the 2D coordinate system to define the rectangle.
- [`kCVImageBufferDisplayMaskRectangle_ReferenceRasterWidthKey`](kcvimagebufferdisplaymaskrectangle_referencerasterwidthkey.md) — Specifies the width in pixels of the 2D coordinate system to define the rectangle.
- [`kCVImageBufferDisplayMaskRectangle_RightEdgePointsKey`](kcvimagebufferdisplaymaskrectangle_rightedgepointskey.md) — Specifies inset points on the right vertical edge of the rectangle.
