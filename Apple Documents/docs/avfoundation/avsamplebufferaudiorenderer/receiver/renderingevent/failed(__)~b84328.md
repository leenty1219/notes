---
title: "AVSampleBufferAudioRenderer.Receiver.RenderingEvent.failed(_:)"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/renderingevent/failed(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/renderingevent/failed(_:)
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVSampleBufferAudioRenderer.Receiver.RenderingEvent.failed(_:)

*Case*

Indicates that the receiver cannot currently enqueue or render sample buffers because of the associated error.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case failed(any Error)
```

## See Also

### Rendering events

- [`AVSampleBufferAudioRenderer.Receiver.RenderingEvent.outputConfigurationChanged`](outputconfigurationchanged.md) — Indicates that the audio output configuration has changed.
- [`AVSampleBufferAudioRenderer.Receiver.RenderingEvent.wasFlushedAutomatically(at:)`](wasflushedautomatically(at_)~0c0297.md) — The enqueued media data has been flushed for a reason other than a call to the `flush()` method.
