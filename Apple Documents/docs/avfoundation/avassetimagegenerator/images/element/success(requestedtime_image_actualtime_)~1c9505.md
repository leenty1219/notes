---
title: "AVAssetImageGenerator.Images.Element.success(requestedTime:image:actualTime:)"
path: /documentation/avfoundation/avassetimagegenerator/images/element/success(requestedtime:image:actualtime:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images/element/success(requestedtime:image:actualtime:)
kind: case
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAssetImageGenerator.Images.Element.success(requestedTime:image:actualTime:)

*Case*

A result that indicates an image generation request succeeded.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
case success(requestedTime: CMTime, image: CGImage, actualTime: CMTime)
```

## Parameters

- `requestedTime`: A time in the video timeline at which you requested an image.
- `image`: An image for the requested time.
- `actualTime`: A time in the video timeline at which the image generator created an image.

## See Also

### Cases

- [`AVAssetImageGenerator.Images.Element.failure(requestedTime:error:)`](failure(requestedtime_error_)~d2bc7b.md) — A result that indicates an image generation request failed.
