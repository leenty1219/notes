---
title: "CIStraighten"
path: /documentation/coreimage/cistraighten
url: https://developer.apple.com/documentation/coreimage/cistraighten
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIStraighten

*Protocol*

The properties you use to configure a straighten filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIStraighten : CIFilterProtocol
```

## Topics

### Instance Properties

- [`angle`](cistraighten/angle.md) — The rotation angle, in radians.
- [`inputImage`](cistraighten/inputimage.md) — The image to use as an input image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`straighten()`](cifilter-swift.class/straighten().md) — Rotates and crops an image.

### Protocols

- [`CIBicubicScaleTransform`](cibicubicscaletransform.md) — The properties you use to configure a bicubic scale transform filter.
- [`CIEdgePreserveUpsample`](ciedgepreserveupsample.md) — The properties you use to configure an edge preserve upsample filter.
- [`CIFourCoordinateGeometryFilter`](cifourcoordinategeometryfilter.md) — The properties you use to configure a geometry adjustment filters that requires four coordinates.
- [`CIKeystoneCorrectionCombined`](cikeystonecorrectioncombined.md) — The properties you use to configure a keystone correction combined filter.
- [`CIKeystoneCorrectionHorizontal`](cikeystonecorrectionhorizontal.md) — The properties you use to configure a keystone correction horizontal filter.
- [`CIKeystoneCorrectionVertical`](cikeystonecorrectionvertical.md) — The properties you use to configure a keystone correction vertical filter.
- [`CILanczosScaleTransform`](cilanczosscaletransform.md) — The properties you use to configure a Lanczos scale transform filter.
- [`CIPerspectiveCorrection`](ciperspectivecorrection.md) — The properties you use to configure a perspective correction filter.
- [`CIPerspectiveRotate`](ciperspectiverotate.md) — The properties you use to configure a perspective rotate filter.
- [`CIPerspectiveTransform`](ciperspectivetransform.md) — The properties you use to configure a perspective transform filter.
- [`CIPerspectiveTransformWithExtent`](ciperspectivetransformwithextent.md) — The properties you use to configure a perspective transform with extent filter.
