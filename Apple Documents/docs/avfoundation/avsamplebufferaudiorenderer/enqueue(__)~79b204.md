---
title: "enqueue(_:)"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/enqueue(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/enqueue(_:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# enqueue(_:)

*Instance Method*

Sends a sample buffer in order to render its contents.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func enqueue(_ sampleBuffer: CMSampleBuffer)
```

## Discussion

The audio in the sample buffer is rendered at the sample buffer’s output presentation timestamp, as interpreted by the timebase.
