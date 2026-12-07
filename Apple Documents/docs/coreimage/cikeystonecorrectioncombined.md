---
title: "CIKeystoneCorrectionCombined"
path: /documentation/coreimage/cikeystonecorrectioncombined
url: https://developer.apple.com/documentation/coreimage/cikeystonecorrectioncombined
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIKeystoneCorrectionCombined

*Protocol*

The properties you use to configure a keystone correction combined filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIKeystoneCorrectionCombined : CIFourCoordinateGeometryFilter
```

## Topics

### Instance Properties

- [`focalLength`](cikeystonecorrectioncombined/focallength.md) — The 35mm equivalent focal length of the input image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CIFourCoordinateGeometryFilter`](cifourcoordinategeometryfilter.md) — The properties you use to configure a geometry adjustment filters that requires four coordinates.

## See Also

### Related Documentation

- [`keystoneCorrectionCombined()`](cifilter-swift.class/keystonecorrectioncombined().md) — Adjusts the image vertically and horizontally to remove distortion.

### Protocols

- [`CIBicubicScaleTransform`](cibicubicscaletransform.md) — The properties you use to configure a bicubic scale transform filter.
- [`CIEdgePreserveUpsample`](ciedgepreserveupsample.md) — The properties you use to configure an edge preserve upsample filter.
- [`CIFourCoordinateGeometryFilter`](cifourcoordinategeometryfilter.md) — The properties you use to configure a geometry adjustment filters that requires four coordinates.
- [`CIKeystoneCorrectionHorizontal`](cikeystonecorrectionhorizontal.md) — The properties you use to configure a keystone correction horizontal filter.
- [`CIKeystoneCorrectionVertical`](cikeystonecorrectionvertical.md) — The properties you use to configure a keystone correction vertical filter.
- [`CILanczosScaleTransform`](cilanczosscaletransform.md) — The properties you use to configure a Lanczos scale transform filter.
- [`CIPerspectiveCorrection`](ciperspectivecorrection.md) — The properties you use to configure a perspective correction filter.
- [`CIPerspectiveRotate`](ciperspectiverotate.md) — The properties you use to configure a perspective rotate filter.
- [`CIPerspectiveTransform`](ciperspectivetransform.md) — The properties you use to configure a perspective transform filter.
- [`CIPerspectiveTransformWithExtent`](ciperspectivetransformwithextent.md) — The properties you use to configure a perspective transform with extent filter.
- [`CIStraighten`](cistraighten.md) — The properties you use to configure a straighten filter.
