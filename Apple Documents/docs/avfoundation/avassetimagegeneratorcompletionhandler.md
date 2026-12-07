---
title: "AVAssetImageGeneratorCompletionHandler"
path: /documentation/avfoundation/avassetimagegeneratorcompletionhandler
url: https://developer.apple.com/documentation/avfoundation/avassetimagegeneratorcompletionhandler
kind: typealias
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAssetImageGeneratorCompletionHandler

*Type Alias*

A type alias for a closure that provides the result of an image generation request.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAssetImageGeneratorCompletionHandler = @Sendable (CMTime, CGImage?, CMTime, AVAssetImageGenerator.Result, (any Error)?) -> Void
```

## Parameters

- `requestedTime`: A time in the video timeline for which to generate an image.
- `image`: A generated image for the requested time.
- `actualTime`: The actual time in the video timeline at which it generated an image. The requested and actual times may differ depending on your image generator configuration including its time tolerance values.
- `result`: A value that indicates the result of the image generation request.
- `error`: An optional error. If an error occurs the system provides an error object that provides the details of the failure.

## See Also

### Generating images

- [`image(at:)`](avassetimagegenerator/image(at_)~217bb2.md) — Generates an image for a requested time.
- [`images(for:)`](avassetimagegenerator/images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`AVAssetImageGenerator.Images`](avassetimagegenerator/images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImageAsynchronously(for:completionHandler:)`](avassetimagegenerator/generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](avassetimagegenerator/generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`cancelAllCGImageGeneration()`](avassetimagegenerator/cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](avassetimagegenerator/copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*
