---
title: "CIRAWDecoderVersion"
path: /documentation/coreimage/cirawdecoderversion
url: https://developer.apple.com/documentation/coreimage/cirawdecoderversion
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIRAWDecoderVersion

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIRAWDecoderVersion
```

## Topics

### Initializers

- [`init(rawValue:)`](cirawdecoderversion/init(rawvalue_)~856649.md)

### Type Properties

- [`none`](cirawdecoderversion/none.md)
- [`version6`](cirawdecoderversion/version6.md)
- [`version6DNG`](cirawdecoderversion/version6dng.md)
- [`version7`](cirawdecoderversion/version7.md)
- [`version7DNG`](cirawdecoderversion/version7dng.md)
- [`version8`](cirawdecoderversion/version8.md)
- [`version8DNG`](cirawdecoderversion/version8dng.md)
- [`version9`](cirawdecoderversion/version9.md)
- [`version9DNG`](cirawdecoderversion/version9dng.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting supported camera models, decoders, and filters

- [`supportedCameraModels`](cirawfilter/supportedcameramodels.md) — An array containing the names of all supported camera models.
- [`supportedDecoderVersions`](cirawfilter/supporteddecoderversions.md) — An array of all supported decoder versions for the given image type.
- [`isColorNoiseReductionSupported`](cirawfilter/iscolornoisereductionsupported.md) — A Boolean that indicates if the current image supports color noise reduction adjustments.
- [`isContrastSupported`](cirawfilter/iscontrastsupported.md) — A Boolean that indicates if the current image supports contrast adjustments.
- [`isDetailSupported`](cirawfilter/isdetailsupported.md) — A Boolean that indicates if the current image supports detail enhancement adjustments.
- [`isLensCorrectionSupported`](cirawfilter/islenscorrectionsupported.md) — A Boolean that indicates if you can enable lens correction for the current image.
- [`isLocalToneMapSupported`](cirawfilter/islocaltonemapsupported.md) — A Boolean that indicates if the current image supports local tone curve adjustments.
- [`isLuminanceNoiseReductionSupported`](cirawfilter/isluminancenoisereductionsupported.md) — A Boolean that indicates if the current image supports luminance noise reduction adjustments.
- [`isMoireReductionSupported`](cirawfilter/ismoirereductionsupported.md) — A Boolean that indicates if the current image supports moire artifact reduction adjustments.
- [`isSharpnessSupported`](cirawfilter/issharpnesssupported.md) — A Boolean that indicates if the current image supports sharpness adjustments.
- [`nativeSize`](cirawfilter/nativesize.md) — The full native size of the unscaled image.
