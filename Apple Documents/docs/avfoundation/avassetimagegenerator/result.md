---
title: "AVAssetImageGenerator.Result"
path: /documentation/avfoundation/avassetimagegenerator/result
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/result
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVAssetImageGenerator.Result

*Enumeration*

Constants that indicate the result of an image generation request.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum Result
```

## Overview

The constants used in the block completion handler for [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md).

## Topics

### Results

- [`AVAssetImageGenerator.Result.succeeded`](result/succeeded.md) — A result that indicates that image generation succeeded.
- [`AVAssetImageGenerator.Result.failed`](result/failed.md) — A result that indicates that image generation failed.
- [`AVAssetImageGenerator.Result.cancelled`](result/cancelled.md) — A result that indicates you canceled image generation.

### Initializers

- [`init(rawValue:)`](result/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data types

- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
