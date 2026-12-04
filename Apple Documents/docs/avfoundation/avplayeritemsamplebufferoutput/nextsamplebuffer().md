---
title: "nextSampleBuffer()"
path: /documentation/avfoundation/avplayeritemsamplebufferoutput/nextsamplebuffer()
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsamplebufferoutput/nextsamplebuffer()
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# nextSampleBuffer()

*Instance Method*

Returns next sample buffer once it becomes available.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
nonisolated func nextSampleBuffer() async -> AVPlayerItemSampleBufferOutput.SampleBufferInSequence?
```

## Discussion

This method will wait indefinitely for the next sample buffer to become available. This method returns nil if the current task is cancelled or if this method is called from a different task.

This method will race with [`nextAvailableSampleBuffer()`](nextavailablesamplebuffer().md) for grabbing the generated sample buffer.

## See Also

### Retrieving sample buffers

- [`nextAvailableSampleBuffer()`](nextavailablesamplebuffer().md) — Returns the next sample buffer if it is already available.
- [`AVPlayerItemSampleBufferOutput.SampleBufferInSequence`](samplebufferinsequence.md) — Holds the information necessary for processing generated sample buffers.
