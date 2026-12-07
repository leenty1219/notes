---
title: "AVSampleBufferVideoRenderer.Receiver.RenderingEvent"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver/renderingevent
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver/renderingevent
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVSampleBufferVideoRenderer.Receiver.RenderingEvent

*Enumeration*

Events that might require intervention after there are no more samples to enqueue, but before rendering has finished.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
enum RenderingEvent
```

## Topics

### Rendering events

- [`AVSampleBufferVideoRenderer.Receiver.RenderingEvent.didFailToDecode(_:)`](renderingevent/didfailtodecode(__)~cd6e99.md) — Indicates that the renderer failed to decode one or more previously enqueued sample buffers.
- [`AVSampleBufferVideoRenderer.Receiver.RenderingEvent.requiresFlushToResumeDecoding(_:)`](renderingevent/requiresflushtoresumedecoding(__)~0fb987.md) — The Receiver requires a flush to continue enqueuing samples.
- [`AVSampleBufferVideoRenderer.Receiver.RenderingEvent.failed(_:)`](renderingevent/failed(__)~b84328.md) — Indicates that the receiver cannot currently enqueue or render sample buffers because of the associated error.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Observing rendering events

- [`renderingEventsAfterFinishedEnqueuing`](renderingeventsafterfinishedenqueuing.md) — A sequence of events that may occur when rendering after enqueuing samples has finished.
