---
title: "image(at:)"
path: /documentation/avfoundation/avassetimagegenerator/image(at:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/image(at:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# image(at:)

*Instance Method*

Generates an image for a requested time.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func image(at time: CMTime) async throws -> (image: CGImage, actualTime: CMTime)
```

## Parameters

- `time`: A time in the asset timeline at which to create an image.

## Return Value

A tuple that contains the image and the time the asset was created.

## Mentioned in

- [Creating images from a video asset](../creating-images-from-a-video-asset.md)

## See Also

### Generating images

- [`images(for:)`](images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`AVAssetImageGenerator.Images`](images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImageAsynchronously(for:completionHandler:)`](generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*
