---
title: "CMSampleBufferSetDataBufferFromAudioBufferList(_:blockBufferAllocator:blockBufferMemoryAllocator:flags:bufferList:)"
path: /documentation/coremedia/cmsamplebuffersetdatabufferfromaudiobufferlist(_:blockbufferallocator:blockbuffermemoryallocator:flags:bufferlist:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetdatabufferfromaudiobufferlist(_:blockbufferallocator:blockbuffermemoryallocator:flags:bufferlist:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetDataBufferFromAudioBufferList(_:blockBufferAllocator:blockBufferMemoryAllocator:flags:bufferList:)

*Function*

Creates a block buffer that contains a copy of the data from an audio buffer list.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetDataBufferFromAudioBufferList(_ sbuf: CMSampleBuffer, blockBufferAllocator blockBufferStructureAllocator: CFAllocator?, blockBufferMemoryAllocator blockBufferBlockAllocator: CFAllocator?, flags: UInt32, bufferList: UnsafePointer<AudioBufferList>) -> OSStatus
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being modified.
- `blockBufferStructureAllocator`: Allocator to use when creating the `CMBlockBuffer` structure.
- `blockBufferBlockAllocator`: Allocator to use for memory block held by the `CMBlockBuffer`.
- `flags`: Flags controlling operation.
- `bufferList`: Buffer list whose data will be copied into the new `CMBlockBuffer`.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

Creates a `CMBlockBuffer` containing a copy of the data from the `AudioBufferList`, and sets that as the sample buffer’s data buffer. The resulting buffer(s) in the sample buffer will be 16-byte-aligned if `kCMSampleBufferFlag_AudioBufferList_Assure16ByteAlignment` is passed in.

## See Also

### Modifying Sample Buffers

- [`CMSampleBufferGetDataBuffer(_:)`](cmsamplebuffergetdatabuffer(__)~1ad225.md) — Returns a block buffer that contains the media data.
- [`CMSampleBufferSetDataBuffer(_:newValue:)`](cmsamplebuffersetdatabuffer(__newvalue_)~e6649b.md) — Sets a block buffer of media data on a sample buffer.
- [`CMSampleBufferGetImageBuffer(_:)`](cmsamplebuffergetimagebuffer(__)~8e2642.md) — Returns an image buffer that contains the media data.
- [`CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(_:bufferListSizeNeededOut:bufferListOut:bufferListSize:blockBufferAllocator:blockBufferMemoryAllocator:flags:blockBufferOut:)`](cmsamplebuffergetaudiobufferlistwithretainedblockbuffer(__bufferlistsizeneededout_bufferlistout_bufferlistsize_blockbuff~be7e3b.md) — Returns an audio buffer list that contains the media data.
- [`CMSampleBufferCopyPCMDataIntoAudioBufferList(_:at:frameCount:into:)`](cmsamplebuffercopypcmdataintoaudiobufferlist(__at_framecount_into_)~182193.md) — Copies PCM audio data from a sample buffer into an audio buffer list.
- [`CMSampleBufferGetAudioStreamPacketDescriptions(_:allocatedSize:packetDescriptionsOut:packetDescriptionsSizeNeededOut:)`](cmsamplebuffergetaudiostreampacketdescriptions(__allocatedsize_packetdescriptionsout_packetdescriptionssizeneededout_)~f74bbf.md) — Creates an array of audio stream packet descriptions.
- [`CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_:packetDescriptionsPointerOut:sizeOut:)`](cmsamplebuffergetaudiostreampacketdescriptionsptr(__packetdescriptionspointerout_sizeout_)~d92dda.md) — Returns a pointer to a constant array of audio stream packet descriptions.
