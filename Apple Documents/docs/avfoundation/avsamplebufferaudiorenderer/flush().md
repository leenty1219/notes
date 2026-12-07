---
title: "flush()"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/flush()
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/flush()
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# flush()

*Instance Method*

Instructs the receiver to discard pending enqueued sample buffers.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func flush()
```

## Discussion

Additional sample buffers can be appended after -flush.
