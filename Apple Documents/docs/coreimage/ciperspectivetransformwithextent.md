---
title: "CIPerspectiveTransformWithExtent"
path: /documentation/coreimage/ciperspectivetransformwithextent
url: https://developer.apple.com/documentation/coreimage/ciperspectivetransformwithextent
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIPerspectiveTransformWithExtent

*Protocol*

The properties you use to configure a perspective transform with extent filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIPerspectiveTransformWithExtent : CIFourCoordinateGeometryFilter
```

## Topics

### Instance Properties

- [`extent`](ciperspectivetransformwithextent/extent.md) — A rectangle that defines the extent of the effect.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CIFourCoordinateGeometryFilter`](cifourcoordinategeometryfilter.md) — The properties you use to configure a geometry adjustment filters that requires four coordinates.

## See Also

### Related Documentation

- [`perspectiveTransformWithExtent()`](cifilter-swift.class/perspectivetransformwithextent().md) — Alters an image’s geometry to adjust the perspective while applying constraints.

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
- [`CIStraighten`](cistraighten.md) — The properties you use to configure a straighten filter.
