---
title: "copyCGImage(at:actualTime:)"
path: /documentation/avfoundation/avassetimagegenerator/copycgimage(at:actualtime:)
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/copycgimage(at:actualtime:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# copyCGImage(at:actualTime:)

*Instance Method*

Returns an image for the asset at or near a specified time.

**Availability:** iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)

```swift
func copyCGImage(at requestedTime: CMTime, actualTime: UnsafeMutablePointer<CMTime>?) throws -> CGImage
```

## Parameters

- `requestedTime`: A time within the asset timeline for which to create an image.
- `actualTime`: Upon return, contains the time at which the image was actually generated.

  If you’re not interested in this information, pass `NULL`.

## Return Value

A [`CGImage`](../../coregraphics/cgimage.md) for the asset at or near a specified time, or `NULL` if the image could not be created.

## Discussion

This method returns the image synchronously.

## See Also

### Generating images

- [`image(at:)`](image(at_)~217bb2.md) — Generates an image for a requested time.
- [`images(for:)`](images(for_)~4c9fab.md) — Generates images for times within the video timeline.
- [`AVAssetImageGenerator.Images`](images.md) — An asynchronous sequence of images created by an image generator.
- [`generateCGImageAsynchronously(for:completionHandler:)`](generatecgimageasynchronously(for_completionhandler_)~c09882.md) — Generates an image asynchronously for a requested time, and returns the result in a callback.
- [`generateCGImagesAsynchronously(forTimes:completionHandler:)`](generatecgimagesasynchronously(fortimes_completionhandler_)~eb149c.md) — Generates images asynchronously for an array of requested times, and returns the results in a callback.
- [`AVAssetImageGeneratorCompletionHandler`](../avassetimagegeneratorcompletionhandler.md) — A type alias for a closure that provides the result of an image generation request.
- [`cancelAllCGImageGeneration()`](cancelallcgimagegeneration().md) — Cancels all pending image generation requests.
