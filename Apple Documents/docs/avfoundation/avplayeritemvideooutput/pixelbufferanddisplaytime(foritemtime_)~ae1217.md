---
title: "pixelBufferAndDisplayTime(forItemTime:)"
path: /documentation/avfoundation/avplayeritemvideooutput/pixelbufferanddisplaytime(foritemtime:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/pixelbufferanddisplaytime(foritemtime:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# pixelBufferAndDisplayTime(forItemTime:)

*Instance Method*

Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func pixelBufferAndDisplayTime(forItemTime itemTime: CMTime) -> (pixelBuffer: CVReadOnlyPixelBuffer?, itemTimeForDisplay: CMTime)
```

## Return Value

A tuple containing the image to be displayed and a CMTime representing the true display deadline for the pixel buffer

## Discussion

- itemTime: A CMTime that expresses a desired item time

Typically you would call this method in response to a CADisplayLink delegate invocation and if hasNewPixelBuffer(forItemTime:) also returns true.

The buffer retrieved from pixelBufferAndDisplayTime(forItemTime:) may itself be nil. A nil pixel buffer communicates that nothing should be displayed for the supplied item time.

## See Also

### Getting pixel buffer data

- [`hasNewPixelBuffer(forItemTime:)`](hasnewpixelbuffer(foritemtime_)~7bd85f.md) — Returns a Boolean value that indicates whether video output is available for the specified item time.
- [`copyPixelBuffer(forItemTime:itemTimeForDisplay:)`](copypixelbuffer(foritemtime_itemtimefordisplay_)~c282a6.md) — Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired. *(deprecated)*
