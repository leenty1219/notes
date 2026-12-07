---
title: "audioStreamPacketDescriptions()"
path: /documentation/coremedia/cmsamplebuffer/audiostreampacketdescriptions()
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/audiostreampacketdescriptions()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# audioStreamPacketDescriptions()

*Instance Method*

Creates an array of audio stream packet descriptions for the variable bytes per packet or variable frames per packet audio data in a sample buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func audioStreamPacketDescriptions() throws -> [AudioStreamPacketDescription]
```

## Return Value

An array of audio stream packet descriptions.

## Discussion

Constant bit rate, constant frames-per-packet audio yields an empty array.

This API is specific to audio format sample buffers, and throws an [`invalidMediaTypeForOperation`](error/invalidmediatypeforoperation.md) error if called on a nonaudio sample buffer.

## See Also

### Modifying Sample Buffers

- [`dataBuffer`](databuffer.md) — A block buffer that contains the media data.
- [`setDataBuffer(_:)`](setdatabuffer(__)~6c8787.md) — Associates a block buffer of media data with a sample buffer.
- [`imageBuffer`](imagebuffer.md) — An image buffer that contains the media data.
- [`withAudioBufferList(blockBufferMemoryAllocator:flags:body:)`](withaudiobufferlist(blockbuffermemoryallocator_flags_body_)~884bb1.md) — Calls a closure with an audio buffer list that contains the data from a sample buffer and a block buffer backing the audio buffers.
- [`setDataBuffer(fromAudioBufferList:blockBufferMemoryAllocator:flags:)`](setdatabuffer(fromaudiobufferlist_blockbuffermemoryallocator_flags_)~431212.md) — Creates a block buffer that contains a copy of the data from an audio buffer list, and sets it as the sample buffer’s data.
- [`copyPCMData(fromRange:into:)`](copypcmdata(fromrange_into_)~8f298f.md) — Copies PCM audio data from a sample buffer into a prepopulated audio buffer list.
- [`withUnsafeAudioStreamPacketDescriptions(_:)`](withunsafeaudiostreampacketdescriptions(__)~3016da.md) — Calls a closure with an audio stream packet description.
- [`singleSampleBuffers()`](singlesamplebuffers().md) — Returns all samples in a sample buffer.
- [`CMSampleBuffer.SingleSampleBuffers`](singlesamplebuffers.md)
