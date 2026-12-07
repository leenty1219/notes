---
title: "AVAssetImageGenerator"
path: /documentation/avfoundation/avassetimagegenerator
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetImageGenerator

*Class*

An object that generates images from a video asset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetImageGenerator
```

## Mentioned in

- [Creating images from a video asset](creating-images-from-a-video-asset.md)

## Overview

Use an image generator to extract images from a video asset at particular times within its timeline.

## Topics

### Creating an image generator

- [`init(asset:)`](avassetimagegenerator/init(asset_)~31277b.md) — Creates an object that generates images for times within a video asset.

### Configuring image generation

- [`maximumSize`](avassetimagegenerator/maximumsize.md) — The maximum size of images to generate.
- [`requestedTimeToleranceBefore`](avassetimagegenerator/requestedtimetolerancebefore.md) — A maximum length of time before the requested time to allow image generation to occur.
- [`requestedTimeToleranceAfter`](avassetimagegenerator/requestedtimetoleranceafter.md) — A maximum length of time after the requested time to allow image generation to occur.
- [`dynamicRangePolicy`](avassetimagegenerator/dynamicrangepolicy-swift.property.md) — The dynamic range policy to use when generating images.
- [`AVAssetImageGenerator.DynamicRangePolicy`](avassetimagegenerator/dynamicrangepolicy-swift.struct.md) — A type that specifies the dynamic range policy to apply when generating images.
- [`appliesPreferredTrackTransform`](avassetimagegenerator/appliespreferredtracktransform.md) — A Boolean value that specifies whether to apply the track matrix or matrices when generating an image from the asset.
- [`apertureMode`](avassetimagegenerator/aperturemode-swift.property.md) — Specifies the aperture mode for the generated image.
- [`AVAssetImageGenerator.ApertureMode`](avassetimagegenerator/aperturemode-swift.struct.md) — Constants that define aperture modes to use when generating images.

### Configuring compositing

- [`videoComposition`](avassetimagegenerator/videocomposition.md) — A video composition to use when extracting images from assets with multiple video tracks.
- [`customVideoCompositor`](avassetimagegenerator/customvideocompositor.md) — A custom video compositor to use when extracting images from assets with multiple video tracks.

### Generating images

- [`image(at:)`](avassetimagegenerator/image(at_)~217bb2.md) — Generates an image for a requested time.
- [`images(for:)`](avassetimagegenerator/images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`AVAssetImageGenerator.Images`](avassetimagegenerator/images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImageAsynchronously(for:completionHandler:)`](avassetimagegenerator/generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](avassetimagegenerator/generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](avassetimagegenerator/cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
- [`copyCGImage(at:actualTime:)`](avassetimagegenerator/copycgimage(at_actualtime_)~4e1197.md) — Returns an image for the asset at or near a specified time. *(deprecated)*

### Accessing the asset

- [`asset`](avassetimagegenerator/asset.md) — The asset that initialized the image generator.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Image generation

- [Creating images from a video asset](creating-images-from-a-video-asset.md) — Display images for specific times within the media timeline by generating images from a video’s frames.
