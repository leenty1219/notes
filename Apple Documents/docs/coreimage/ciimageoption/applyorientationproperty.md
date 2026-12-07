---
title: "applyOrientationProperty"
path: /documentation/coreimage/ciimageoption/applyorientationproperty
url: https://developer.apple.com/documentation/coreimage/ciimageoption/applyorientationproperty
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# applyOrientationProperty

*Type Property*

The key for transforming an image according to orientation metadata.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static let applyOrientationProperty: CIImageOption
```

## Discussion

Images can contain metadata that reveals the orientation at capture time.  You can load this metadata into [`CIImage`](../ciimage.md) with [`imageWithContentsOfURL:`](../ciimage/imagewithcontentsofurl_~979f79.md) or [`init(data:)`](../ciimage/init(data_)~bd64cf.md) when the captured image contains orientation metadata.  Use any of the `initWith:options:` methods if the [`properties`](properties.md) ([`NSDictionary`](../../foundation/nsdictionary.md) of metadata properties) option is also provided.

If the value of this key is true, then calls to [`imageWithContentsOfURL:options:`](../ciimage/imagewithcontentsofurl_options_~c8f713.md) and [`imageWithData:options:`](../ciimage/imagewithdata_options_~a57d7e.md) will return the image transformed according to its orientation metadata.

## See Also

### Type Properties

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
- [`nearestSampling`](nearestsampling.md) — The key into the properties dictionary to indicate whether to use nearest-neighbor sampling.
- [`properties`](properties.md) — The key for image metadata properties.
- [`providerTileSize`](providertilesize.md) — A key for the image tiles size. The associated value is an `NSArray` that contains`NSNumber` objects for the dimensions of the image tiles requested from the image provider.
