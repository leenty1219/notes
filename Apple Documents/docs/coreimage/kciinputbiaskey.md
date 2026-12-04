---
title: "kCIInputBiasKey"
path: /documentation/coreimage/kciinputbiaskey
url: https://developer.apple.com/documentation/coreimage/kciinputbiaskey
kind: var
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# kCIInputBiasKey

*Global Variable*

Simple bias value.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
let kCIInputBiasKey: String
```

## Discussion

A key for the simple bias value to use along with the exposure adjustment ([`kCIInputEVKey`](kciinputevkey.md)). The associated value must be an [`NSNumber`](../foundation/nsnumber.md) object that specifies floating-point value. The value has no effect if the image used for initialization is not RAW.

## See Also

### Constants

- [`decoderVersion`](cirawfilteroption/decoderversion.md) — A key for the version number of the method to be used for decoding. A newly initialized object defaults to the newest available decoder version for the given image type. You can request an alternative, older version to maintain compatibi... *(deprecated)*
- [`supportedDecoderVersions`](cirawfilteroption/supporteddecoderversions.md) — A key for the supported decoder versions. *(deprecated)*
- [`boostAmount`](cirawfilteroption/boostamount.md) — A key for the amount of boost to apply to an image. *(deprecated)*
- [`neutralChromaticityX`](cirawfilteroption/neutralchromaticityx.md) — The x value of the chromaticity. *(deprecated)*
- [`neutralChromaticityY`](cirawfilteroption/neutralchromaticityy.md) — The y value of the chromaticity. *(deprecated)*
- [`neutralTemperature`](cirawfilteroption/neutraltemperature.md) — A key for neutral temperature. *(deprecated)*
- [`neutralTint`](cirawfilteroption/neutraltint.md) — A key for the neutral tint. *(deprecated)*
- [`neutralLocation`](cirawfilteroption/neutrallocation.md) — A key for the neutral position. Use this key to set the location in geometric coordinates of the unrotated output image that should be used as neutral. You cannot query this value; it is undefined for reading. The associated value is a t... *(deprecated)*
- [`scaleFactor`](cirawfilteroption/scalefactor.md) — A key for the scale factor. *(deprecated)*
- [`allowDraftMode`](cirawfilteroption/allowdraftmode.md) — A key for allowing draft mode. *(deprecated)*
- [`ignoreImageOrientation`](cirawfilteroption/ignoreimageorientation.md) — A key for specifying whether to ignore the image orientation *(deprecated)*
- [`imageOrientation`](cirawfilteroption/imageorientation.md) — A key for the image orientation. *(deprecated)*
- [`enableSharpening`](cirawfilteroption/enablesharpening.md) — A key for the sharpening state. *(deprecated)*
- [`enableChromaticNoiseTracking`](cirawfilteroption/enablechromaticnoisetracking.md) — A key for progressive chromatic noise tracking (based on ISO and exposure time). *(deprecated)*
- [`noiseReductionAmount`](cirawfilteroption/noisereductionamount.md) — A key for the amount to reduce noise in the image. *(deprecated)*
