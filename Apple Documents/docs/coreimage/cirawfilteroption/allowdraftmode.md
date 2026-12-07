---
title: "allowDraftMode"
path: /documentation/coreimage/cirawfilteroption/allowdraftmode
url: https://developer.apple.com/documentation/coreimage/cirawfilteroption/allowdraftmode
kind: property
module: Core Image
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# allowDraftMode

*Type Property*

A key for allowing draft mode.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
static let allowDraftMode: CIRAWFilterOption
```

## Discussion

The associated value is a Boolean value packaged as an [`NSNumber`](../../foundation/nsnumber.md) object.  It’s best not to use draft mode if the image needs to be drawn without draft mode at a later time, because changing the value from `true` to `false` is an expensive operation. If the optional scale factor is smaller than a certain value, additionally setting draft mode can improve image decoding speed without any perceivable loss of quality. However, turning on draft mode does not have any effect if the scale factor is not below this threshold.

## See Also

### Type Properties

- [`activeKeys`](activekeys.md) — A key for the set of input keys available for use. *(deprecated)*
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
- [`linearSpaceFilter`](linearspacefilter.md) — A key for the filter to apply to the image while it is temporarily in a linear color space as part of  RAW image processing. The associated value must be a [`CIFilter`](../cifilter-swift.class.md) object. *(deprecated)*
