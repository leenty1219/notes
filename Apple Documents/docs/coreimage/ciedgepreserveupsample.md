---
title: "CIEdgePreserveUpsample"
path: /documentation/coreimage/ciedgepreserveupsample
url: https://developer.apple.com/documentation/coreimage/ciedgepreserveupsample
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIEdgePreserveUpsample

*Protocol*

The properties you use to configure an edge preserve upsample filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIEdgePreserveUpsample : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](ciedgepreserveupsample/inputimage.md) — The image to use as an input image.
- [`lumaSigma`](ciedgepreserveupsample/lumasigma.md) — A value that specifies the influence of the input image’s luma information on the upsampling operation.
- [`smallImage`](ciedgepreserveupsample/smallimage.md) — The image that the filter upsamples.
- [`spatialSigma`](ciedgepreserveupsample/spatialsigma.md) — A value that specifies the influence of the input image’s spatial information on the upsampling operation.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`edgePreserveUpsample()`](cifilter-swift.class/edgepreserveupsample().md) — Creates a high-quality upscaled image.

### Protocols

- [`CIBicubicScaleTransform`](cibicubicscaletransform.md) — The properties you use to configure a bicubic scale transform filter.
- [`CIFourCoordinateGeometryFilter`](cifourcoordinategeometryfilter.md) — The properties you use to configure a geometry adjustment filters that requires four coordinates.
- [`CIKeystoneCorrectionCombined`](cikeystonecorrectioncombined.md) — The properties you use to configure a keystone correction combined filter.
- [`CIKeystoneCorrectionHorizontal`](cikeystonecorrectionhorizontal.md) — The properties you use to configure a keystone correction horizontal filter.
- [`CIKeystoneCorrectionVertical`](cikeystonecorrectionvertical.md) — The properties you use to configure a keystone correction vertical filter.
- [`CILanczosScaleTransform`](cilanczosscaletransform.md) — The properties you use to configure a Lanczos scale transform filter.
- [`CIPerspectiveCorrection`](ciperspectivecorrection.md) — The properties you use to configure a perspective correction filter.
- [`CIPerspectiveRotate`](ciperspectiverotate.md) — The properties you use to configure a perspective rotate filter.
- [`CIPerspectiveTransform`](ciperspectivetransform.md) — The properties you use to configure a perspective transform filter.
- [`CIPerspectiveTransformWithExtent`](ciperspectivetransformwithextent.md) — The properties you use to configure a perspective transform with extent filter.
- [`CIStraighten`](cistraighten.md) — The properties you use to configure a straighten filter.
