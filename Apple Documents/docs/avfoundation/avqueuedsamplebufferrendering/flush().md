---
title: "flush()"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/flush()
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/flush()
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# flush()

*Instance Method*

Discards all pending enqueued sample buffers.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func flush()
```

## Discussion

It is not possible to determine which sample buffers have been decoded for video. The next frame passed to [`enqueue(_:)`](enqueue(__)~79b204.md) should be an IDR frame (also known as a key frame or sync sample).
