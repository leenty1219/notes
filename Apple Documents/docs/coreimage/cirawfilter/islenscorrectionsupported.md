---
title: "isLensCorrectionSupported"
path: /documentation/coreimage/cirawfilter/islenscorrectionsupported
url: https://developer.apple.com/documentation/coreimage/cirawfilter/islenscorrectionsupported
kind: property
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# isLensCorrectionSupported

*Instance Property*

A Boolean that indicates if you can enable lens correction for the current image.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var isLensCorrectionSupported: Bool { get }
```

## Discussion

If this value is `true`, you can enable lens correction on the image by setting [`isLensCorrectionEnabled`](islenscorrectionenabled.md) to `true`.

## See Also

### Inspecting supported camera models, decoders, and filters

- [`supportedCameraModels`](supportedcameramodels.md) — An array containing the names of all supported camera models.
- [`supportedDecoderVersions`](supporteddecoderversions.md) — An array of all supported decoder versions for the given image type.
- [`CIRAWDecoderVersion`](../cirawdecoderversion.md)
- [`isColorNoiseReductionSupported`](iscolornoisereductionsupported.md) — A Boolean that indicates if the current image supports color noise reduction adjustments.
- [`isContrastSupported`](iscontrastsupported.md) — A Boolean that indicates if the current image supports contrast adjustments.
- [`isDetailSupported`](isdetailsupported.md) — A Boolean that indicates if the current image supports detail enhancement adjustments.
- [`isLocalToneMapSupported`](islocaltonemapsupported.md) — A Boolean that indicates if the current image supports local tone curve adjustments.
- [`isLuminanceNoiseReductionSupported`](isluminancenoisereductionsupported.md) — A Boolean that indicates if the current image supports luminance noise reduction adjustments.
- [`isMoireReductionSupported`](ismoirereductionsupported.md) — A Boolean that indicates if the current image supports moire artifact reduction adjustments.
- [`isSharpnessSupported`](issharpnesssupported.md) — A Boolean that indicates if the current image supports sharpness adjustments.
- [`nativeSize`](nativesize.md) — The full native size of the unscaled image.
