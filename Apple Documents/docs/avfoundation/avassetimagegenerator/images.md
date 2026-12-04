---
title: "AVAssetImageGenerator.Images"
path: /documentation/avfoundation/avassetimagegenerator/images
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images
kind: struct
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAssetImageGenerator.Images

*Structure*

An asynchronous sequence of images created by an image generator.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
struct Images
```

## Mentioned in

- [Creating images from a video asset](../creating-images-from-a-video-asset.md)

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](images/makeasynciterator().md) — Creates an asynchronous iterator that produces elements of this type.

### Iterating elements

- [`next()`](images/next().md) — Returns the next element in the sequence.
- [`AVAssetImageGenerator.Images.Element`](images/element.md) — An element that provides the result of an image generation request.

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.
- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Generating images

- [`image(at:)`](image(at_)~217bb2.md) — Generates an image for a requested time.
- [`images(for:)`](images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`generateCGImageAsynchronously(for:completionHandler:)`](generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*
