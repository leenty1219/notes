---
title: "expandToHDR"
path: /documentation/coreimage/ciimageoption/expandtohdr
url: https://developer.apple.com/documentation/coreimage/ciimageoption/expandtohdr
kind: property
module: Core Image
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# expandToHDR

*Type Property*

A Boolean value that indicates whether to read Gain Map HDR images as HDR.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let expandToHDR: CIImageOption
```

## See Also

### Related Documentation

- [Applying Apple HDR effect to your photos](../../appkit/applying-apple-hdr-effect-to-your-photos.md) — You can decode and apply Apple’s HDR gain map to your own images.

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
- [`nearestSampling`](nearestsampling.md) — The key into the properties dictionary to indicate whether to use nearest-neighbor sampling.
- [`properties`](properties.md) — The key for image metadata properties.
- [`providerTileSize`](providertilesize.md) — A key for the image tiles size. The associated value is an `NSArray` that contains`NSNumber` objects for the dimensions of the image tiles requested from the image provider.
