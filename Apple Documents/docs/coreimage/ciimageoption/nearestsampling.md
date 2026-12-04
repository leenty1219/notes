---
title: "nearestSampling"
path: /documentation/coreimage/ciimageoption/nearestsampling
url: https://developer.apple.com/documentation/coreimage/ciimageoption/nearestsampling
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# nearestSampling

*Type Property*

The key into the properties dictionary to indicate whether to use nearest-neighbor sampling.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static let nearestSampling: CIImageOption
```

## Discussion

The value for this key is an [`NSNumber`](../../foundation/nsnumber.md) containing a Boolean value specifying whether the image should be sampled using nearest neighbor behavior.  An unspecified value defaults to linear sampling.

## See Also

### Type Properties

- [`applyOrientationProperty`](applyorientationproperty.md) — The key for transforming an image according to orientation metadata.
- [`auxiliaryDepth`](auxiliarydepth.md) — The key into the properties dictionary indicating whether to return an auxiliary depth image.
- [`auxiliaryDisparity`](auxiliarydisparity.md) — The key into the properties dictionary indicating whether to return an auxiliary disparity image.
- [`auxiliaryHDRGainMap`](auxiliaryhdrgainmap.md)
- [`auxiliaryPortraitEffectsMatte`](auxiliaryportraiteffectsmatte.md) — The key into the properties dictionary indicating whether to return auxiliary portrait effects matte.
- [`auxiliarySemanticSegmentationGlassesMatte`](auxiliarysemanticsegmentationglassesmatte.md)
- [`auxiliarySemanticSegmentationHairMatte`](auxiliarysemanticsegmentationhairmatte.md)
- [`auxiliarySemanticSegmentationSkinMatte`](auxiliarysemanticsegmentationskinmatte.md)
- [`auxiliarySemanticSegmentationSkyMatte`](auxiliarysemanticsegmentationskymatte.md)
- [`auxiliarySemanticSegmentationTeethMatte`](auxiliarysemanticsegmentationteethmatte.md)
- [`cacheImmediately`](cacheimmediately.md)
- [`colorSpace`](colorspace.md) — The key for a color space.
- [`expandToHDR`](expandtohdr.md) — A Boolean value that indicates whether to read Gain Map HDR images as HDR.
- [`properties`](properties.md) — The key for image metadata properties.
- [`providerTileSize`](providertilesize.md) — A key for the image tiles size. The associated value is an `NSArray` that contains`NSNumber` objects for the dimensions of the image tiles requested from the image provider.
