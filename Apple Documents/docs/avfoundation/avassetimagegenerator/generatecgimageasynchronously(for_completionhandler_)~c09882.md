---
title: "generateCGImageAsynchronously(for:completionHandler:)"
path: /documentation/avfoundation/avassetimagegenerator/generatecgimageasynchronously(for:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/generatecgimageasynchronously(for:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# generateCGImageAsynchronously(for:completionHandler:)

*Instance Method*

Generates an image asynchronously for a requested time, and returns the result in a callback.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func generateCGImageAsynchronously(for requestedTime: CMTime, completionHandler handler: @escaping @Sendable (CGImage?, CMTime, (any Error)?) -> Void)
```

## Parameters

- `requestedTime`: A time in the video timeline for which to generate an image. The requested time and actual time at which it generates an image may differ depending on the generator’s time tolerance settings.
- `handler`: A callback that the image generator invokes with the result of the request.

## Discussion

Swift clients should use the asynchronous [`image(at:)`](image(at_)~217bb2.md) method instead.

## Topics

### Data types

- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`AVAssetImageGenerator.Result`](result.md) — Constants that indicate the result of an image generation request.

## See Also

### Generating images

- [`image(at:)`](image(at_)~217bb2.md) — Generates an image for a requested time.
- [`images(for:)`](images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`AVAssetImageGenerator.Images`](images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*
