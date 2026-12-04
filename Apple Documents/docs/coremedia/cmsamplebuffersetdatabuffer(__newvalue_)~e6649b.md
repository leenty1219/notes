---
title: "CMSampleBufferSetDataBuffer(_:newValue:)"
path: /documentation/coremedia/cmsamplebuffersetdatabuffer(_:newvalue:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetdatabuffer(_:newvalue:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetDataBuffer(_:newValue:)

*Function*

Sets a block buffer of media data on a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetDataBuffer(_ sbuf: CMSampleBuffer, newValue dataBuffer: CMBlockBuffer) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer being modified.
- `dataBuffer`: `CMBlockBuffer` of data being associated with.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

If successful, this operation retains the `dataBuffer`. This allows the caller to release the `dataBuffer` after calling this API, if it has no further need to reference it. This is a write-once operation; it fails if the `CMSampleBuffer` already has a `dataBuffer`. This API allows a `CMSampleBuffer` to exist, with timing and format information, before the associated data shows up.Example of usage: Some media services may have access to sample size, timing, and format information before the data is read. Such services may create `CMSampleBuffers` with that information and insert them into queues early, and use this API to attach the `CMBlockBuffers` later, when the data becomes ready.

## See Also

### Modifying Sample Buffers

- [`CMSampleBufferGetDataBuffer(_:)`](cmsamplebuffergetdatabuffer(__)~1ad225.md) — Returns a block buffer that contains the media data.
- [`CMSampleBufferGetImageBuffer(_:)`](cmsamplebuffergetimagebuffer(__)~8e2642.md) — Returns an image buffer that contains the media data.
- [`CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(_:bufferListSizeNeededOut:bufferListOut:bufferListSize:blockBufferAllocator:blockBufferMemoryAllocator:flags:blockBufferOut:)`](cmsamplebuffergetaudiobufferlistwithretainedblockbuffer(__bufferlistsizeneededout_bufferlistout_bufferlistsize_blockbuff~be7e3b.md) — Returns an audio buffer list that contains the media data.
- [`CMSampleBufferSetDataBufferFromAudioBufferList(_:blockBufferAllocator:blockBufferMemoryAllocator:flags:bufferList:)`](cmsamplebuffersetdatabufferfromaudiobufferlist(__blockbufferallocator_blockbuffermemoryallocator_flags_bufferlist_)~4fa36d.md) — Creates a block buffer that contains a copy of the data from an audio buffer list.
- [`CMSampleBufferCopyPCMDataIntoAudioBufferList(_:at:frameCount:into:)`](cmsamplebuffercopypcmdataintoaudiobufferlist(__at_framecount_into_)~182193.md) — Copies PCM audio data from a sample buffer into an audio buffer list.
- [`CMSampleBufferGetAudioStreamPacketDescriptions(_:allocatedSize:packetDescriptionsOut:packetDescriptionsSizeNeededOut:)`](cmsamplebuffergetaudiostreampacketdescriptions(__allocatedsize_packetdescriptionsout_packetdescriptionssizeneededout_)~f74bbf.md) — Creates an array of audio stream packet descriptions.
- [`CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_:packetDescriptionsPointerOut:sizeOut:)`](cmsamplebuffergetaudiostreampacketdescriptionsptr(__packetdescriptionspointerout_sizeout_)~d92dda.md) — Returns a pointer to a constant array of audio stream packet descriptions.
