---
title: "AVAssetImageGenerator.DynamicRangePolicy"
path: /documentation/avfoundation/avassetimagegenerator/dynamicrangepolicy-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/dynamicrangepolicy-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# AVAssetImageGenerator.DynamicRangePolicy

*Structure*

A type that specifies the dynamic range policy to apply when generating images.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
struct DynamicRangePolicy
```

## Topics

### Policies

- [`forceSDR`](dynamicrangepolicy-swift.struct/forcesdr.md) — A policy that forces conversion to standard dynamic range.
- [`matchSource`](dynamicrangepolicy-swift.struct/matchsource.md) — A policy that preserves the color parameters of the source media.

### Initializers

- [`init(rawValue:)`](dynamicrangepolicy-swift.struct/init(rawvalue_)~856649.md)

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
- [`appliesPreferredTrackTransform`](appliespreferredtracktransform.md) — A Boolean value that specifies whether to apply the track matrix or matrices when generating an image from the asset.
- [`apertureMode`](aperturemode-swift.property.md) — Specifies the aperture mode for the generated image.
- [`AVAssetImageGenerator.ApertureMode`](aperturemode-swift.struct.md) — Constants that define aperture modes to use when generating images.
