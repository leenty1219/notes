---
title: "apertureMode"
path: /documentation/avfoundation/avassetimagegenerator/aperturemode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/aperturemode-swift.property
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# apertureMode

*Instance Property*

Specifies the aperture mode for the generated image.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var apertureMode: AVAssetImageGenerator.ApertureMode? { get set }
```

## Discussion

The default value is [`cleanAperture`](aperturemode-swift.struct/cleanaperture.md).

## See Also

### Configuring image generation

- [`maximumSize`](maximumsize.md) — The maximum size of images to generate.
- [`requestedTimeToleranceBefore`](requestedtimetolerancebefore.md) — A maximum length of time before the requested time to allow image generation to occur.
- [`requestedTimeToleranceAfter`](requestedtimetoleranceafter.md) — A maximum length of time after the requested time to allow image generation to occur.
- [`dynamicRangePolicy`](dynamicrangepolicy-swift.property.md) — The dynamic range policy to use when generating images.
- [`AVAssetImageGenerator.DynamicRangePolicy`](dynamicrangepolicy-swift.struct.md) — A type that specifies the dynamic range policy to apply when generating images.
- [`appliesPreferredTrackTransform`](appliespreferredtracktransform.md) — A Boolean value that specifies whether to apply the track matrix or matrices when generating an image from the asset.
- [`AVAssetImageGenerator.ApertureMode`](aperturemode-swift.struct.md) — Constants that define aperture modes to use when generating images.
