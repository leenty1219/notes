---
title: "AVAssetImageGenerator.Images.Element"
path: /documentation/avfoundation/avassetimagegenerator/images/element
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images/element
kind: enum
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAssetImageGenerator.Images.Element

*Enumeration*

An element that provides the result of an image generation request.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
@frozen enum Element
```

## Topics

### Cases

- [`AVAssetImageGenerator.Images.Element.success(requestedTime:image:actualTime:)`](element/success(requestedtime_image_actualtime_)~1c9505.md) — A result that indicates an image generation request succeeded.
- [`AVAssetImageGenerator.Images.Element.failure(requestedTime:error:)`](element/failure(requestedtime_error_)~d2bc7b.md) — A result that indicates an image generation request failed.

### Accessing image data

- [`image`](element/image.md) — An image for a requested time.
- [`requestedTime`](element/requestedtime.md) — A time in the video timeline at which you request an image.
- [`actualTime`](element/actualtime.md) — The actual time in the video timeline at which the image generator creates the image.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Iterating elements

- [`next()`](next().md) — Returns the next element in the sequence.
