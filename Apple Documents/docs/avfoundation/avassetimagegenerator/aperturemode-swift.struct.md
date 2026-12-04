---
title: "AVAssetImageGenerator.ApertureMode"
path: /documentation/avfoundation/avassetimagegenerator/aperturemode-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/aperturemode-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetImageGenerator.ApertureMode

*Structure*

Constants that define aperture modes to use when generating images.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
struct ApertureMode
```

## Topics

### Aperture modes

- [`cleanAperture`](aperturemode-swift.struct/cleanaperture.md) — A mode that applies both pixel aspect ratio and clean aperture.
- [`encodedPixels`](aperturemode-swift.struct/encodedpixels.md) — A mode that applies neither pixel aspect ratio nor clean aperture.
- [`productionAperture`](aperturemode-swift.struct/productionaperture.md) — A mode that applies only pixel aspect ratio.

### Initializers

- [`init(rawValue:)`](aperturemode-swift.struct/init(rawvalue_)~856649.md) — Creates an aperture mode with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring image generation

- [`maximumSize`](maximumsize.md) — The maximum size of images to generate.
- [`requestedTimeToleranceBefore`](requestedtimetolerancebefore.md) — A maximum length of time before the requested time to allow image generation to occur.
- [`requestedTimeToleranceAfter`](requestedtimetoleranceafter.md) — A maximum length of time after the requested time to allow image generation to occur.
- [`dynamicRangePolicy`](dynamicrangepolicy-swift.property.md) — The dynamic range policy to use when generating images.
- [`AVAssetImageGenerator.DynamicRangePolicy`](dynamicrangepolicy-swift.struct.md) — A type that specifies the dynamic range policy to apply when generating images.
- [`appliesPreferredTrackTransform`](appliespreferredtracktransform.md) — A Boolean value that specifies whether to apply the track matrix or matrices when generating an image from the asset.
- [`apertureMode`](aperturemode-swift.property.md) — Specifies the aperture mode for the generated image.
