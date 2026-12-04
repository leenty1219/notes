---
title: "AVSampleBufferVideoRenderer.Receiver.RenderingEvent.failed(_:)"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver/renderingevent/failed(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver/renderingevent/failed(_:)
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVSampleBufferVideoRenderer.Receiver.RenderingEvent.failed(_:)

*Case*

Indicates that the receiver cannot currently enqueue or render sample buffers because of the associated error.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
case failed(any Error)
```

## See Also

### Rendering events

- [`AVSampleBufferVideoRenderer.Receiver.RenderingEvent.didFailToDecode(_:)`](didfailtodecode(__)~cd6e99.md) — Indicates that the renderer failed to decode one or more previously enqueued sample buffers.
- [`AVSampleBufferVideoRenderer.Receiver.RenderingEvent.requiresFlushToResumeDecoding(_:)`](requiresflushtoresumedecoding(__)~0fb987.md) — The Receiver requires a flush to continue enqueuing samples.
