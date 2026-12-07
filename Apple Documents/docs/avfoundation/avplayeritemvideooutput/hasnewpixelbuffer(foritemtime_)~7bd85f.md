---
title: "hasNewPixelBuffer(forItemTime:)"
path: /documentation/avfoundation/avplayeritemvideooutput/hasnewpixelbuffer(foritemtime:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/hasnewpixelbuffer(foritemtime:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# hasNewPixelBuffer(forItemTime:)

*Instance Method*

Returns a Boolean value that indicates whether video output is available for the specified item time.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
func hasNewPixelBuffer(forItemTime itemTime: CMTime) -> Bool
```

## Parameters

- `itemTime`: The item time to query. The time value is relative to the [`AVPlayerItem`](../avplayeritem.md) object with which the receiver is associated.

## Return Value

[`true`](../../swift/true.md) if there is available video output that has not been previously acquired or [`false`](../../swift/false.md) if there is not.

## Discussion

This method returns [`true`](../../swift/true.md) if the video data at the specified time has not yet been acquired or is different from the video that was acquired previously. If you require multiple objects to acquire video output from the same [`AVPlayerItem`](../avplayeritem.md) object, you should create separate `AVPlayerItemVideoOutput` objects for each.

## See Also

### Getting pixel buffer data

- [`copyPixelBuffer(forItemTime:itemTimeForDisplay:)`](copypixelbuffer(foritemtime_itemtimefordisplay_)~c282a6.md) — Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired. *(deprecated)*
- [`pixelBufferAndDisplayTime(forItemTime:)`](pixelbufferanddisplaytime(foritemtime_)~ae1217.md) — Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired
