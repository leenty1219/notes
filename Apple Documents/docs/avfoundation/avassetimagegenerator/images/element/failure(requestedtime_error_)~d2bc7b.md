---
title: "AVAssetImageGenerator.Images.Element.failure(requestedTime:error:)"
path: /documentation/avfoundation/avassetimagegenerator/images/element/failure(requestedtime:error:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images/element/failure(requestedtime:error:)
kind: case
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAssetImageGenerator.Images.Element.failure(requestedTime:error:)

*Case*

A result that indicates an image generation request failed.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
case failure(requestedTime: CMTime, error: any Error)
```

## Parameters

- `requestedTime`: A time in the video timeline at which you requested an image.
- `error`: An error that indicates the reason for the failure.

## See Also

### Cases

- [`AVAssetImageGenerator.Images.Element.success(requestedTime:image:actualTime:)`](success(requestedtime_image_actualtime_)~1c9505.md) — A result that indicates an image generation request succeeded.
