---
title: "AVSampleBufferAudioRenderer.Receiver.RenderingEvent.outputConfigurationChanged"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/renderingevent/outputconfigurationchanged
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/renderingevent/outputconfigurationchanged
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVSampleBufferAudioRenderer.Receiver.RenderingEvent.outputConfigurationChanged

*Case*

Indicates that the audio output configuration has changed.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case outputConfigurationChanged
```

## See Also

### Rendering events

- [`AVSampleBufferAudioRenderer.Receiver.RenderingEvent.wasFlushedAutomatically(at:)`](wasflushedautomatically(at_)~0c0297.md) — The enqueued media data has been flushed for a reason other than a call to the `flush()` method.
- [`AVSampleBufferAudioRenderer.Receiver.RenderingEvent.failed(_:)`](failed(__)~b84328.md) — Indicates that the receiver cannot currently enqueue or render sample buffers because of the associated error.
