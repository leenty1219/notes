---
title: "AVPlayerItemSampleBufferOutput.SampleBufferInSequence"
path: /documentation/avfoundation/avplayeritemsamplebufferoutput/samplebufferinsequence
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsamplebufferoutput/samplebufferinsequence
kind: struct
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVPlayerItemSampleBufferOutput.SampleBufferInSequence

*Structure*

Holds the information necessary for processing generated sample buffers.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct SampleBufferInSequence
```

## Topics

### Initializers

- [`init(sampleBuffer:sequenceWasRestarted:)`](samplebufferinsequence/init(samplebuffer_sequencewasrestarted_)~d81aa6.md)

### Instance Properties

- [`sampleBuffer`](samplebufferinsequence/samplebuffer.md) — Sample buffer containing media data.
- [`sequenceWasRestarted`](samplebufferinsequence/sequencewasrestarted.md) — Indicates the very first buffer in a new sequence produced by this output. Seeking or changing playback direction will start a new sequence of buffers. If you have any sample buffers queued from the previous sequence, these should be dis...

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Retrieving sample buffers

- [`nextAvailableSampleBuffer()`](nextavailablesamplebuffer().md) — Returns the next sample buffer if it is already available.
- [`nextSampleBuffer()`](nextsamplebuffer().md) — Returns next sample buffer once it becomes available.
