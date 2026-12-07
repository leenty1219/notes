---
title: "renderedLegibleOutput(_:didOutputRenderedCaptionImages:forItemTime:)"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutputpushdelegate/renderedlegibleoutput(_:didoutputrenderedcaptionimages:foritemtime:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutputpushdelegate/renderedlegibleoutput(_:didoutputrenderedcaptionimages:foritemtime:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# renderedLegibleOutput(_:didOutputRenderedCaptionImages:forItemTime:)

*Instance Method*

Tells the delegate that new rendered caption images are available.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
optional func renderedLegibleOutput(_ output: AVPlayerItemRenderedLegibleOutput, didOutputRenderedCaptionImages captionImages: [AVRenderedCaptionImage], forItemTime itemTime: CMTime)
```

## Parameters

- `output`: The rendered legible output object.
- `captionImages`: An array of [`AVRenderedCaptionImage`](../avrenderedcaptionimage.md) objects. A caption object consists of a [CVPixelBuffer](../../corevideo/cvpixelbuffer-q2e.md) and its associated position, in pixels, relative to the video frame.
- `itemTime`: The item time at which to present the caption images.
