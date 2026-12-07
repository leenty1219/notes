---
title: "stopRequestingMediaData()"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/stoprequestingmediadata()
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/stoprequestingmediadata()
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# stopRequestingMediaData()

*Instance Method*

Cancels any current [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) call.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func stopRequestingMediaData()
```

## Discussion

Always pair a call to [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) with this method. You can call this method from inside or outside of the requesting method’s block parameter.

## See Also

### Requesting media

- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the receiver is able to accept more sample buffers. *(deprecated)*
- [`enqueue(_:)`](enqueue(__)~79b204.md) — Sends a sample buffer to the queue for rendering. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the target to invoke a client-supplied block in order to gather sample buffers for playback. *(deprecated)*
