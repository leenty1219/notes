---
title: "isCapturingStillImage"
path: /documentation/avfoundation/avcapturestillimageoutput/iscapturingstillimage
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/iscapturingstillimage
kind: property
module: AVFoundation
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1), macOS 10.8+ (deprecated 10.15)"
---

# isCapturingStillImage

*Instance Property*

Indicates whether a still image is being captured.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1), macOS 10.8+ (deprecated 10.15)

```swift
var isCapturingStillImage: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) when a still image is being captured, and [`false`](../../swift/false.md) when no still image capture is underway.

This property supports key-value observing.

## See Also

### Capturing an image

- [`captureStillImageAsynchronously(from:completionHandler:)`](capturestillimageasynchronously(from_completionhandler_)~fc3443.md) — Initiates a still image capture and returns immediately. *(deprecated)*
