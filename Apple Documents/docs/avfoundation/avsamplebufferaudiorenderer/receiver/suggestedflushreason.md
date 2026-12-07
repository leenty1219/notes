---
title: "AVSampleBufferAudioRenderer.Receiver.SuggestedFlushReason"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/suggestedflushreason
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/suggestedflushreason
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVSampleBufferAudioRenderer.Receiver.SuggestedFlushReason

*Enumeration*

Reasons the receiver suggests the client flush and re-enqueue.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum SuggestedFlushReason
```

## Topics

### Flush reasons

- [`AVSampleBufferAudioRenderer.Receiver.SuggestedFlushReason.outputConfigurationChanged`](suggestedflushreason/outputconfigurationchanged.md) — The audio output configuration has changed.
- [`AVSampleBufferAudioRenderer.Receiver.SuggestedFlushReason.wasFlushedAutomatically(at:)`](suggestedflushreason/wasflushedautomatically(at_)~0c0297.md) — The enqueued media data has been flushed for a reason other than a call to the `flush()` method.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Flushing the receiver

- [`flush()`](flush().md) — Instructs the receiver to discard pending enqueued sample buffers.
- [`flush(fromSourceTime:)`](flush(fromsourcetime_)~8827df.md) — Flushes enqueued sample buffers with presentation time stamps later than or equal to the specified time. This method suspends until the flush is completed.
