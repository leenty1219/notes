---
title: "copyPixelBuffer(forItemTime:itemTimeForDisplay:)"
path: /documentation/avfoundation/avplayeritemvideooutput/copypixelbuffer(foritemtime:itemtimefordisplay:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/copypixelbuffer(foritemtime:itemtimefordisplay:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# copyPixelBuffer(forItemTime:itemTimeForDisplay:)

*Instance Method*

Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired.

**Availability:** iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func copyPixelBuffer(forItemTime itemTime: CMTime, itemTimeForDisplay outItemTimeForDisplay: UnsafeMutablePointer<CMTime>?) -> CVPixelBuffer?
```

## Parameters

- `itemTime`: The time at which you want to retrieve the image from the item.
- `outItemTimeForDisplay`: The time by which you intend to use the returned pixel buffer. You may specify `nil` for this parameter if you do not have a specific deadline.

## Return Value

A pixel buffer containing the image data to display or `nil` if nothing should be displayed at the specified time. The caller is responsible for calling [`CVBufferRelease`](../../corevideo/cvbufferrelease.md) on the returned data when it is no longer needed.

## Discussion

Typically, you call this method in response to a CVDisplayLink callback or a [`CADisplayLink`](../../quartzcore/cadisplaylink.md) delegate method call when the [`hasNewPixelBuffer(forItemTime:)`](hasnewpixelbuffer(foritemtime_)~7bd85f.md) method also returns [`true`](../../swift/true.md).

After calling this method, the video output object marks the pixel buffer data as having been acquired. This causes the [`hasNewPixelBuffer(forItemTime:)`](hasnewpixelbuffer(foritemtime_)~7bd85f.md) method to return [`false`](../../swift/false.md) unless newer data becomes available.

## See Also

### Getting pixel buffer data

- [`hasNewPixelBuffer(forItemTime:)`](hasnewpixelbuffer(foritemtime_)~7bd85f.md) — Returns a Boolean value that indicates whether video output is available for the specified item time.
- [`pixelBufferAndDisplayTime(forItemTime:)`](pixelbufferanddisplaytime(foritemtime_)~ae1217.md) — Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired
