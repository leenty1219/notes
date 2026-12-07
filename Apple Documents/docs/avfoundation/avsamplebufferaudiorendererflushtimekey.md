---
title: "AVSampleBufferAudioRendererFlushTimeKey"
path: /documentation/avfoundation/avsamplebufferaudiorendererflushtimekey
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorendererflushtimekey
kind: var
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# AVSampleBufferAudioRendererFlushTimeKey

*Global Variable*

The key that indicates the presentation timestamp of the first queued sample that was flushed.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
let AVSampleBufferAudioRendererFlushTimeKey: String
```

## Discussion

The value for this key is an [`NSValue`](../foundation/nsvalue.md) object that wraps a [`CMTime`](../coremedia/cmtime.md) value.

## See Also

### Removing queued buffers

- [`flush(fromSourceTime:completionHandler:)`](avsamplebufferaudiorenderer/flush(fromsourcetime_completionhandler_)~3cc400.md) — Flushes queued sample buffers with presentation time stamps later than or equal to the specified time. *(deprecated)*
