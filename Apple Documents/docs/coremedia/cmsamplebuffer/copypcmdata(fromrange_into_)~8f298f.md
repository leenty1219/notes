---
title: "copyPCMData(fromRange:into:)"
path: /documentation/coremedia/cmsamplebuffer/copypcmdata(fromrange:into:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/copypcmdata(fromrange:into:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# copyPCMData(fromRange:into:)

*Instance Method*

Copies PCM audio data from a sample buffer into a prepopulated audio buffer list.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func copyPCMData(fromRange range: Range<Int>, into bufferList: UnsafeMutablePointer<AudioBufferList>) throws
```

## Parameters

- `range`: The range of the data buffer to copy from.
- `bufferList`: The audio buffer list to populate.

## Discussion

The audio buffer list must contain the same number of channels, and must be appropriately sized for its data buffers to hold the specified number of frames. This API is specific to audio format sample buffers, and throws an [`invalidMediaTypeForOperation`](error/invalidmediatypeforoperation.md) if called with a nonaudio sample buffer. Likewise, this method throws an error if the sample buffer doesn’t contain PCM audio data or if its data buffer isn’t ready.

## See Also

### Modifying Sample Buffers

- [`dataBuffer`](databuffer.md) — A block buffer that contains the media data.
- [`setDataBuffer(_:)`](setdatabuffer(__)~6c8787.md) — Associates a block buffer of media data with a sample buffer.
- [`imageBuffer`](imagebuffer.md) — An image buffer that contains the media data.
- [`withAudioBufferList(blockBufferMemoryAllocator:flags:body:)`](withaudiobufferlist(blockbuffermemoryallocator_flags_body_)~884bb1.md) — Calls a closure with an audio buffer list that contains the data from a sample buffer and a block buffer backing the audio buffers.
- [`setDataBuffer(fromAudioBufferList:blockBufferMemoryAllocator:flags:)`](setdatabuffer(fromaudiobufferlist_blockbuffermemoryallocator_flags_)~431212.md) — Creates a block buffer that contains a copy of the data from an audio buffer list, and sets it as the sample buffer’s data.
- [`audioStreamPacketDescriptions()`](audiostreampacketdescriptions().md) — Creates an array of audio stream packet descriptions for the variable bytes per packet or variable frames per packet audio data in a sample buffer.
- [`withUnsafeAudioStreamPacketDescriptions(_:)`](withunsafeaudiostreampacketdescriptions(__)~3016da.md) — Calls a closure with an audio stream packet description.
- [`singleSampleBuffers()`](singlesamplebuffers().md) — Returns all samples in a sample buffer.
- [`CMSampleBuffer.SingleSampleBuffers`](singlesamplebuffers.md)
