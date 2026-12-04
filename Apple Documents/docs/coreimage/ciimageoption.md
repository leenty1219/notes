---
title: "CIImageOption"
path: /documentation/coreimage/ciimageoption
url: https://developer.apple.com/documentation/coreimage/ciimageoption
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIImageOption

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIImageOption
```

## Topics

### Initializers

- [`init(rawValue:)`](ciimageoption/init(rawvalue_)~856649.md)

### Type Properties

- [`applyOrientationProperty`](ciimageoption/applyorientationproperty.md) — The key for transforming an image according to orientation metadata.
- [`auxiliaryDepth`](ciimageoption/auxiliarydepth.md) — The key into the properties dictionary indicating whether to return an auxiliary depth image.
- [`auxiliaryDisparity`](ciimageoption/auxiliarydisparity.md) — The key into the properties dictionary indicating whether to return an auxiliary disparity image.
- [`auxiliaryHDRGainMap`](ciimageoption/auxiliaryhdrgainmap.md)
- [`auxiliaryPortraitEffectsMatte`](ciimageoption/auxiliaryportraiteffectsmatte.md) — The key into the properties dictionary indicating whether to return auxiliary portrait effects matte.
- [`auxiliarySemanticSegmentationGlassesMatte`](ciimageoption/auxiliarysemanticsegmentationglassesmatte.md)
- [`auxiliarySemanticSegmentationHairMatte`](ciimageoption/auxiliarysemanticsegmentationhairmatte.md)
- [`auxiliarySemanticSegmentationSkinMatte`](ciimageoption/auxiliarysemanticsegmentationskinmatte.md)
- [`auxiliarySemanticSegmentationSkyMatte`](ciimageoption/auxiliarysemanticsegmentationskymatte.md)
- [`auxiliarySemanticSegmentationTeethMatte`](ciimageoption/auxiliarysemanticsegmentationteethmatte.md)
- [`cacheImmediately`](ciimageoption/cacheimmediately.md)
- [`colorSpace`](ciimageoption/colorspace.md) — The key for a color space.
- [`expandToHDR`](ciimageoption/expandtohdr.md) — A Boolean value that indicates whether to read Gain Map HDR images as HDR.
- [`nearestSampling`](ciimageoption/nearestsampling.md) — The key into the properties dictionary to indicate whether to use nearest-neighbor sampling.
- [`properties`](ciimageoption/properties.md) — The key for image metadata properties.
- [`providerTileSize`](ciimageoption/providertilesize.md) — A key for the image tiles size. The associated value is an `NSArray` that contains`NSNumber` objects for the dimensions of the image tiles requested from the image provider.
- [`providerUserInfo`](ciimageoption/provideruserinfo.md) — A key for data needed by the image provider. The associated value is an object that contains the needed data.
- [`textureFormat`](ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
- [`textureTarget`](ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`toneMapHDRtoSDR`](ciimageoption/tonemaphdrtosdr.md)
- [`contentHeadroom`](ciimageoption/contentheadroom.md)
- [`applyCleanAperture`](ciimageoption/applycleanaperture.md) — A Boolean value to control whether an image created with a CVPixelBuffer or an IOSurface should be cropped and offset according clean aperture attachments.
- [`contentAverageLightLevel`](ciimageoption/contentaveragelightlevel.md) — A value for overriding the automatic behavior of the Content Average Light Level property when creating an image.
- [`subsampleFactor`](ciimageoption/subsamplefactor.md) — The factor by which to scale down a returned images.
- [`typeIdentifierHint`](ciimageoption/typeidentifierhint.md) — The uniform type identifier string to use in cases where a file’s format cannot be conclusively determined based solely on its contents.
- [`useHardwareAcceleration`](ciimageoption/usehardwareacceleration.md) — A Boolean value specifying that using hardware is preferred when decoding.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
