---
title: "colorSpace"
path: /documentation/coreimage/ciimageoption/colorspace
url: https://developer.apple.com/documentation/coreimage/ciimageoption/colorspace
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# colorSpace

*Type Property*

The key for a color space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
static let colorSpace: CIImageOption
```

## Discussion

For more information on this data type see [`CGColorSpace`](../../coregraphics/cgcolorspace.md). Typically you use this option when you need to load an elevation, mask, normal vector, or RAW sensor data directly from a file without color correcting it. This constant specifies to override Core Image, which, by default, assumes that data is in GenericRGB.

The value you supply for this dictionary key must be a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) data type. If a value for this key isn’t supplied, the image’s [`colorSpace`](../ciimage/colorspace.md) dictionary are populated automatically by calling [`CGImageSourceCopyPropertiesAtIndex(_:_:_:)`](../../imageio/cgimagesourcecopypropertiesatindex(______)~fd808b.md). To request that Core Image perform no color management, specify the [`NSNull`](../../foundation/nsnull.md) object as the value for this key. Use this option for images that don’t contain color data (such as elevation maps, normal vector maps, and sampled function tables).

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
- [`expandToHDR`](expandtohdr.md) — A Boolean value that indicates whether to read Gain Map HDR images as HDR.
- [`nearestSampling`](nearestsampling.md) — The key into the properties dictionary to indicate whether to use nearest-neighbor sampling.
- [`properties`](properties.md) — The key for image metadata properties.
- [`providerTileSize`](providertilesize.md) — A key for the image tiles size. The associated value is an `NSArray` that contains`NSNumber` objects for the dimensions of the image tiles requested from the image provider.
