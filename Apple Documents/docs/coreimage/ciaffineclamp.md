---
title: "CIAffineClamp"
path: /documentation/coreimage/ciaffineclamp
url: https://developer.apple.com/documentation/coreimage/ciaffineclamp
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIAffineClamp

*Protocol*

The properties you use to configure an affine clamp filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIAffineClamp : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](ciaffineclamp/inputimage.md) — The image to use as an input image.
- [`transform`](ciaffineclamp/transform.md) — The transform to apply to the image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`affineClamp()`](cifilter-swift.class/affineclamp().md) — Performs a transform on the image and extends the image edges to infinity.

### Protocols

- [`CIAffineTile`](ciaffinetile.md) — The properties you use to configure an affine tile filter.
- [`CIEightfoldReflectedTile`](cieightfoldreflectedtile.md) — The properties you use to configure an eightfold reflected tile filter.
- [`CIFourfoldReflectedTile`](cifourfoldreflectedtile.md) — The properties you use to configure a fourfold reflected tile filter.
- [`CIFourfoldRotatedTile`](cifourfoldrotatedtile.md) — The properties you use to configure a fourfold rotated tile filter.
- [`CIFourfoldTranslatedTile`](cifourfoldtranslatedtile.md) — The properties you use to configure a fourfold translated tile filter.
- [`CIGlideReflectedTile`](ciglidereflectedtile.md) — The properties you use to configure a glide reflected tile filter.
- [`CIKaleidoscope`](cikaleidoscope.md) — The properties you use to configure a kaleidoscope filter.
- [`CIOpTile`](cioptile.md) — The properties you use to configure an optical tile filter.
- [`CIParallelogramTile`](ciparallelogramtile.md) — The properties you use to configure a parallelogram tile filter.
- [`CIPerspectiveTile`](ciperspectivetile.md) — The properties you use to configure a perspective tile filter.
- [`CISixfoldReflectedTile`](cisixfoldreflectedtile.md) — The properties you use to configure a sixfold reflected tile filter.
- [`CISixfoldRotatedTile`](cisixfoldrotatedtile.md) — The properties you use to configure a sixfold rotated tile filter.
- [`CITriangleKaleidoscope`](citrianglekaleidoscope.md) — The properties you use to configure a triangle kaleidoscope filter.
- [`CITriangleTile`](citriangletile.md) — The properties you use to configure a triangle tile filter.
- [`CITwelvefoldReflectedTile`](citwelvefoldreflectedtile.md) — The properties you use to configure a twelvefold reflected tile filter.
