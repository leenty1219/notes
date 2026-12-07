---
title: "isMoireReductionSupported"
path: /documentation/coreimage/cirawfilter/ismoirereductionsupported
url: https://developer.apple.com/documentation/coreimage/cirawfilter/ismoirereductionsupported
kind: property
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# isMoireReductionSupported

*Instance Property*

A Boolean that indicates if the current image supports moire artifact reduction adjustments.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var isMoireReductionSupported: Bool { get }
```

## Discussion

If this value is `true`, you can adjust the amount of moire artifact reduction to apply to the image by setting [`moireReductionAmount`](moirereductionamount.md).

## See Also

### Inspecting supported camera models, decoders, and filters

- [`supportedCameraModels`](supportedcameramodels.md) — An array containing the names of all supported camera models.
- [`supportedDecoderVersions`](supporteddecoderversions.md) — An array of all supported decoder versions for the given image type.
- [`CIRAWDecoderVersion`](../cirawdecoderversion.md)
- [`isColorNoiseReductionSupported`](iscolornoisereductionsupported.md) — A Boolean that indicates if the current image supports color noise reduction adjustments.
- [`isContrastSupported`](iscontrastsupported.md) — A Boolean that indicates if the current image supports contrast adjustments.
- [`isDetailSupported`](isdetailsupported.md) — A Boolean that indicates if the current image supports detail enhancement adjustments.
- [`isLensCorrectionSupported`](islenscorrectionsupported.md) — A Boolean that indicates if you can enable lens correction for the current image.
- [`isLocalToneMapSupported`](islocaltonemapsupported.md) — A Boolean that indicates if the current image supports local tone curve adjustments.
- [`isLuminanceNoiseReductionSupported`](isluminancenoisereductionsupported.md) — A Boolean that indicates if the current image supports luminance noise reduction adjustments.
- [`isSharpnessSupported`](issharpnesssupported.md) — A Boolean that indicates if the current image supports sharpness adjustments.
- [`nativeSize`](nativesize.md) — The full native size of the unscaled image.
