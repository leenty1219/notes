---
title: "moireAmount"
path: /documentation/coreimage/cirawfilteroption/moireamount
url: https://developer.apple.com/documentation/coreimage/cirawfilteroption/moireamount
kind: property
module: Core Image
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# moireAmount

*Type Property*

The amount of moiré reduction to apply.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
static let moireAmount: CIRAWFilterOption
```

## Discussion

A key for an [`NSNumber`](../../foundation/nsnumber.md) object containing a double that expresses the amount of moiré reduction applied to an image.

## Discussion

The range of valid moiré reduction is 0.0 to 1.0.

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
