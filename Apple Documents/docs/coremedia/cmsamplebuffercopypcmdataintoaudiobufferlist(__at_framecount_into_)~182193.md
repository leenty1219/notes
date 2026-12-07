---
title: "CMSampleBufferCopyPCMDataIntoAudioBufferList(_:at:frameCount:into:)"
path: /documentation/coremedia/cmsamplebuffercopypcmdataintoaudiobufferlist(_:at:framecount:into:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffercopypcmdataintoaudiobufferlist(_:at:framecount:into:)
kind: func
module: Core Media
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferCopyPCMDataIntoAudioBufferList(_:at:frameCount:into:)

*Function*

Copies PCM audio data from a sample buffer into an audio buffer list.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferCopyPCMDataIntoAudioBufferList(_ sbuf: CMSampleBuffer, at frameOffset: Int32, frameCount numFrames: Int32, into bufferList: UnsafeMutablePointer<AudioBufferList>) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer containing the PCM audio data to be copied.
- `frameOffset`: The frame offset number from which to begin the copy.
- `numFrames`: The total number of frames to copy.
- `bufferList`: The audio buffer list to populate.

## Discussion

The [`AudioBufferList`](../coreaudiotypes/audiobufferlist.md) must contain the same number of channels and its data buffers must be sized to hold the specified number of frames.

This API is specific to audio format sample buffers, and will return `kCMSampleBufferError_InvalidMediaTypeForOperation` if called with a non-audio sample buffer. It will return an error if the sample buffer doesn’t contain PCM audio data or if its data buffer isn’t ready.

## See Also

### Modifying Sample Buffers

- [`CMSampleBufferGetDataBuffer(_:)`](cmsamplebuffergetdatabuffer(__)~1ad225.md) — Returns a block buffer that contains the media data.
- [`CMSampleBufferSetDataBuffer(_:newValue:)`](cmsamplebuffersetdatabuffer(__newvalue_)~e6649b.md) — Sets a block buffer of media data on a sample buffer.
- [`CMSampleBufferGetImageBuffer(_:)`](cmsamplebuffergetimagebuffer(__)~8e2642.md) — Returns an image buffer that contains the media data.
- [`CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(_:bufferListSizeNeededOut:bufferListOut:bufferListSize:blockBufferAllocator:blockBufferMemoryAllocator:flags:blockBufferOut:)`](cmsamplebuffergetaudiobufferlistwithretainedblockbuffer(__bufferlistsizeneededout_bufferlistout_bufferlistsize_blockbuff~be7e3b.md) — Returns an audio buffer list that contains the media data.
- [`CMSampleBufferSetDataBufferFromAudioBufferList(_:blockBufferAllocator:blockBufferMemoryAllocator:flags:bufferList:)`](cmsamplebuffersetdatabufferfromaudiobufferlist(__blockbufferallocator_blockbuffermemoryallocator_flags_bufferlist_)~4fa36d.md) — Creates a block buffer that contains a copy of the data from an audio buffer list.
- [`CMSampleBufferGetAudioStreamPacketDescriptions(_:allocatedSize:packetDescriptionsOut:packetDescriptionsSizeNeededOut:)`](cmsamplebuffergetaudiostreampacketdescriptions(__allocatedsize_packetdescriptionsout_packetdescriptionssizeneededout_)~f74bbf.md) — Creates an array of audio stream packet descriptions.
- [`CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_:packetDescriptionsPointerOut:sizeOut:)`](cmsamplebuffergetaudiostreampacketdescriptionsptr(__packetdescriptionspointerout_sizeout_)~d92dda.md) — Returns a pointer to a constant array of audio stream packet descriptions.
