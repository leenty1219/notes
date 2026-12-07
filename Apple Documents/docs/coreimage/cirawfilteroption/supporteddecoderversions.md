---
title: "supportedDecoderVersions"
path: /documentation/coreimage/cirawfilteroption/supporteddecoderversions
url: https://developer.apple.com/documentation/coreimage/cirawfilteroption/supporteddecoderversions
kind: property
module: Core Image
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# supportedDecoderVersions

*Type Property*

A key for the supported decoder versions.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
static let supportedDecoderVersions: CIRAWFilterOption
```

## Discussion

The associated value is  an [`NSArray`](../../foundation/nsarray.md) object that contains all supported decoder versions for the given image type, sorted in increasingly newer order. Each entry is an [`NSDictionary`](../../foundation/nsdictionary.md) object that contains key-value pairs. All entries represent a valid version identifier that can be passed as the `kCIDecoderVersion` value for the key `kCIDecoderMethodKey`. Version values are read-only; attempting to set this value raises an exception. Currently, the only defined key is `@"version"` which has as its value an [`NSString`](../../foundation/nsstring.md) that uniquely describing a given decoder version. This string might not be suitable for user interface display.

## See Also

### Type Properties

- [`activeKeys`](activekeys.md) — A key for the set of input keys available for use. *(deprecated)*
- [`allowDraftMode`](allowdraftmode.md) — A key for allowing draft mode. *(deprecated)*
- [`baselineExposure`](baselineexposure.md) — The amount of baseline exposure applied. *(deprecated)*
- [`boostAmount`](boostamount.md) — A key for the amount of boost to apply to an image. *(deprecated)*
- [`boostShadowAmount`](boostshadowamount.md) — A key for the amount to boost the shadow areas of the image. *(deprecated)*
- [`ciInputEnableEDRModeKey`](ciinputenableedrmodekey.md) *(deprecated)*
- [`ciInputLocalToneMapAmountKey`](ciinputlocaltonemapamountkey.md) *(deprecated)*
- [`colorNoiseReductionAmount`](colornoisereductionamount.md) — A key for the amount of noise reduction to apply to color data in the image. *(deprecated)*
- [`decoderVersion`](decoderversion.md) — A key for the version number of the method to be used for decoding. A newly initialized object defaults to the newest available decoder version for the given image type. You can request an alternative, older version to maintain compatibi... *(deprecated)*
- [`disableGamutMap`](disablegamutmap.md) — Whether or not to disable gamut mapping. *(deprecated)*
- [`enableChromaticNoiseTracking`](enablechromaticnoisetracking.md) — A key for progressive chromatic noise tracking (based on ISO and exposure time). *(deprecated)*
- [`enableSharpening`](enablesharpening.md) — A key for the sharpening state. *(deprecated)*
- [`enableVendorLensCorrection`](enablevendorlenscorrection.md) — A key for whether to automatically correct for image distortion from known lenses. *(deprecated)*
- [`ignoreImageOrientation`](ignoreimageorientation.md) — A key for specifying whether to ignore the image orientation *(deprecated)*
- [`imageOrientation`](imageorientation.md) — A key for the image orientation. *(deprecated)*
