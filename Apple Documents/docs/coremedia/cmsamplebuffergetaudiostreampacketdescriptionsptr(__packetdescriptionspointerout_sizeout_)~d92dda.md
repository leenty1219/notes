---
title: "CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_:packetDescriptionsPointerOut:sizeOut:)"
path: /documentation/coremedia/cmsamplebuffergetaudiostreampacketdescriptionsptr(_:packetdescriptionspointerout:sizeout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergetaudiostreampacketdescriptionsptr(_:packetdescriptionspointerout:sizeout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_:packetDescriptionsPointerOut:sizeOut:)

*Function*

Returns a pointer to a constant array of audio stream packet descriptions.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_ sbuf: CMSampleBuffer, packetDescriptionsPointerOut: UnsafeMutablePointer<UnsafePointer<AudioStreamPacketDescription>?>?, sizeOut packetDescriptionsSizeOut: UnsafeMutablePointer<Int>?) -> OSStatus
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being modified.
- `packetDescriptionsPointerOut`: On output, contains pointer to a constant array of `AudioStreamPacketDescriptions`. May be `NULL`.
- `packetDescriptionsSizeOut`: Size in bytes of constant array of `AudioStreamPacketDescriptions`. May be `NULL`.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

Returns a pointer to (and size of) a constant array of `AudioStreamPacketDescriptions` for the variable bytes per packet or variable frames per packet audio data in the provided `CMSampleBuffer`. The pointer will remain valid as long as the buffer continues to be retained.

Constant bit rate, constant frames-per-packet audio yields a return value of `noErr` and no packet descriptions.

This API is specific to audio format sample buffers, and will return `kCMSampleBufferError_InvalidMediaTypeForOperation` if called with a non-audio sample buffer.

## See Also

### Modifying Sample Buffers

- [`CMSampleBufferGetDataBuffer(_:)`](cmsamplebuffergetdatabuffer(__)~1ad225.md) — Returns a block buffer that contains the media data.
- [`CMSampleBufferSetDataBuffer(_:newValue:)`](cmsamplebuffersetdatabuffer(__newvalue_)~e6649b.md) — Sets a block buffer of media data on a sample buffer.
- [`CMSampleBufferGetImageBuffer(_:)`](cmsamplebuffergetimagebuffer(__)~8e2642.md) — Returns an image buffer that contains the media data.
- [`CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(_:bufferListSizeNeededOut:bufferListOut:bufferListSize:blockBufferAllocator:blockBufferMemoryAllocator:flags:blockBufferOut:)`](cmsamplebuffergetaudiobufferlistwithretainedblockbuffer(__bufferlistsizeneededout_bufferlistout_bufferlistsize_blockbuff~be7e3b.md) — Returns an audio buffer list that contains the media data.
- [`CMSampleBufferSetDataBufferFromAudioBufferList(_:blockBufferAllocator:blockBufferMemoryAllocator:flags:bufferList:)`](cmsamplebuffersetdatabufferfromaudiobufferlist(__blockbufferallocator_blockbuffermemoryallocator_flags_bufferlist_)~4fa36d.md) — Creates a block buffer that contains a copy of the data from an audio buffer list.
- [`CMSampleBufferCopyPCMDataIntoAudioBufferList(_:at:frameCount:into:)`](cmsamplebuffercopypcmdataintoaudiobufferlist(__at_framecount_into_)~182193.md) — Copies PCM audio data from a sample buffer into an audio buffer list.
- [`CMSampleBufferGetAudioStreamPacketDescriptions(_:allocatedSize:packetDescriptionsOut:packetDescriptionsSizeNeededOut:)`](cmsamplebuffergetaudiostreampacketdescriptions(__allocatedsize_packetdescriptionsout_packetdescriptionssizeneededout_)~f74bbf.md) — Creates an array of audio stream packet descriptions.
