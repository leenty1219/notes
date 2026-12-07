---
title: "CITriangleKaleidoscope"
path: /documentation/coreimage/citrianglekaleidoscope
url: https://developer.apple.com/documentation/coreimage/citrianglekaleidoscope
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CITriangleKaleidoscope

*Protocol*

The properties you use to configure a triangle kaleidoscope filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CITriangleKaleidoscope : CIFilterProtocol
```

## Topics

### Instance Properties

- [`decay`](citrianglekaleidoscope/decay.md) — A value that determines how fast the color fades from the center triangle.
- [`inputImage`](citrianglekaleidoscope/inputimage.md) — The image to use as an input image.
- [`point`](citrianglekaleidoscope/point.md) — The x and y position to use as the center of the triangular area in the input image.
- [`rotation`](citrianglekaleidoscope/rotation.md) — The rotation angle of the triangle.
- [`size`](citrianglekaleidoscope/size.md) — The size, in pixels, of the triangle.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`triangleKaleidoscope()`](cifilter-swift.class/trianglekaleidoscope().md) — Create a triangular kaleidoscope effect and then tiles the result.

### Protocols

- [`CIAffineClamp`](ciaffineclamp.md) — The properties you use to configure an affine clamp filter.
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
- [`CITriangleTile`](citriangletile.md) — The properties you use to configure a triangle tile filter.
- [`CITwelvefoldReflectedTile`](citwelvefoldreflectedtile.md) — The properties you use to configure a twelvefold reflected tile filter.
