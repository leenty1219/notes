---
title: "generateCGImagesAsynchronously(forTimes:completionHandler:)"
path: /documentation/avfoundation/avassetimagegenerator/generatecgimagesasynchronously(fortimes:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/generatecgimagesasynchronously(fortimes:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# generateCGImagesAsynchronously(forTimes:completionHandler:)

*Instance Method*

Generates images asynchronously for an array of requested times, and returns the results in a callback.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func generateCGImagesAsynchronously(forTimes requestedTimes: [NSValue], completionHandler handler: @escaping AVAssetImageGeneratorCompletionHandler)
```

## Parameters

- `requestedTimes`: An array of times, contained in NSValue objects, in the video timeline for which to generate images.
- `handler`: A callback that the image generator invokes for each requested image time.

## Discussion

Swift clients should prefer the asynchronous `images(for:)` method instead.

## Topics

### Data types

- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`AVAssetImageGenerator.Result`](result.md) — Constants that indicate the result of an image generation request.

## See Also

### Generating images

- [`image(at:)`](image(at_)~217bb2.md) — Generates an image for a requested time.
- [`images(for:)`](images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`AVAssetImageGenerator.Images`](images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImageAsynchronously(for:completionHandler:)`](generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*
