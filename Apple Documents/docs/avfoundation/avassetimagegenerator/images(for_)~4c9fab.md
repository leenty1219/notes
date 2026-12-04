---
title: "images(for:)"
path: /documentation/avfoundation/avassetimagegenerator/images(for:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images(for:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# images(for:)

*Instance Method*

Generates images for times within the video timeline.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func images(for times: [CMTime]) -> sending AVAssetImageGenerator.Images
```

## Parameters

- `times`: An array of times within the asset timeline to create images.

## Return Value

An asynchronous sequence of images.

## Mentioned in

- [Creating images from a video asset](../creating-images-from-a-video-asset.md)

## Topics

### Generated image sequence

- [`AVAssetImageGenerator.Images`](images.md) — An asynchronous sequence of images created by an image generator.

## See Also

### Generating images

- [`image(at:)`](image(at_)~217bb2.md) — Generates an image for a requested time.
- [`AVAssetImageGenerator.Images`](images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImageAsynchronously(for:completionHandler:)`](generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*
