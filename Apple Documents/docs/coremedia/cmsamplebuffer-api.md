---
title: "CMSampleBuffer"
path: /documentation/coremedia/cmsamplebuffer-api
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer-api
kind: collectionGroup
module: Core Media
---

# CMSampleBuffer

*API Collection*

An object that contains zero or more media samples of a uniform media type.

## Overview

Sample buffers are Core Foundation objects that the system uses to move media sample data through the media pipeline. An instance of `CMSampleBuffer` contains zero or more compressed (or uncompressed) samples of a particular media type and contains one of the following:

- A [`CMBlockBuffer`](cmblockbuffer.md) of one or more media samples
- A [CVImageBuffer](../corevideo/cvimagebuffer-q40.md), a reference to the format description for the stream of `CMSampleBuffers`, size and timing information for each of the contained media samples, and both buffer-level and sample-level attachments

A sample buffer can contain both sample-level and buffer-level attachments. Each individual sample in a buffer may provide attachments that include information such as timestamps and video frame dependencies. You read and write sample-level attachments using the [`CMSampleBufferGetSampleAttachmentsArray(_:createIfNecessary:)`](cmsamplebuffergetsampleattachmentsarray(__createifnecessary_)~7c4ff4.md) function. Buffer-level attachments provide information about the buffer as a whole, such as playback speed and actions to perform upon consuming the buffer. You can read and write buffer-level attachments using the APIs described in [CMAttachment](cmattachment-api.md) and the keys listed under [Sample Attachment Keys](sample-attachment-keys.md).

It’s possible for a sample buffer to describe samples it doesn’t yet contain. For example, some media services may have access to sample size, timing, and format information before they read the data. Such services may create sample buffers with that information and insert them into queues early, and attach (or fill) the buffer of media data later, when it becomes ready. Sample buffers have the concept of data-readiness, which means you can test, set, and force them to become ready “now.” It’s also possible for a sample buffer to contain nothing but a special buffer-level attachment that describes a media stream event (for example, “discontinuity: drain and reset decoder before processing the next `CMSampleBuffer`”).

## Topics

### Creating Sample Buffers

- [`CMSampleBufferCreateReady(allocator:dataBuffer:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)`](cmsamplebuffercreateready(allocator_databuffer_formatdescription_samplecount_sampletimingentrycount_sampletimingarray_sa~ead9bb.md) — Creates a sample buffer with media data.
- [`CMSampleBufferCreateReadyWithImageBuffer(allocator:imageBuffer:formatDescription:sampleTiming:sampleBufferOut:)`](cmsamplebuffercreatereadywithimagebuffer(allocator_imagebuffer_formatdescription_sampletiming_samplebufferout_)~91ea61.md) — Creates a sample buffer with image data.
- [`CMAudioSampleBufferCreateReadyWithPacketDescriptions(allocator:dataBuffer:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatereadywithpacketdescriptions(allocator_databuffer_formatdescription_samplecount_presentationtime~52f4aa.md) — Creates a sample buffer with packet descriptions.
- [`CMSampleBufferCreateWithMakeDataReadyHandler(_:_:_:_:_:_:_:_:_:_:_:)`](cmsamplebuffercreatewithmakedatareadyhandler(______________________)~e81e1a.md) — Creates a sample buffer with a handler to make the data ready for use.
- [`CMSampleBufferCreateForImageBufferWithMakeDataReadyHandler(_:_:_:_:_:_:_:)`](cmsamplebuffercreateforimagebufferwithmakedatareadyhandler(______________)~308032.md) — Creates a sample buffer with an image buffer and a handler to make the data ready for use.
- [`CMAudioSampleBufferCreateWithPacketDescriptionsAndMakeDataReadyHandler(_:_:_:_:_:_:_:_:_:)`](cmaudiosamplebuffercreatewithpacketdescriptionsandmakedatareadyhandler(__________________)~02be19.md) — Creates a sample buffer with packet descriptions and a handler to make the data ready for use.
- [`CMSampleBufferCreate(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)`](cmsamplebuffercreate(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescription_samplecount_sampletim~2729f5.md) — Creates a sample buffer with a callback to make the data ready for use.
- [`CMSampleBufferCreateForImageBuffer(allocator:imageBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleTiming:sampleBufferOut:)`](cmsamplebuffercreateforimagebuffer(allocator_imagebuffer_dataready_makedatareadycallback_refcon_formatdescription_sample~733c44.md) — Creates a sample buffer with an image buffer and a callback to make the data ready for use.
- [`CMAudioSampleBufferCreateWithPacketDescriptions(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatewithpacketdescriptions(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescri~93f40c.md) — Creates a sample buffer with packet descriptions and a callback to make the data ready for use.

### Copying Sample Buffers

- [`CMSampleBufferCreateCopy(allocator:sampleBuffer:sampleBufferOut:)`](cmsamplebuffercreatecopy(allocator_samplebuffer_samplebufferout_)~c07d5e.md) — Creates a copy of a sample buffer.
- [`CMSampleBufferCreateCopyWithNewTiming(allocator:sampleBuffer:sampleTimingEntryCount:sampleTimingArray:sampleBufferOut:)`](cmsamplebuffercreatecopywithnewtiming(allocator_samplebuffer_sampletimingentrycount_sampletimingarray_samplebufferout_)~9691fd.md) — Creates a copy of a sample buffer with new timing information.
- [`CMSampleBufferCopySampleBufferForRange(allocator:sampleBuffer:sampleRange:sampleBufferOut:)`](cmsamplebuffercopysamplebufferforrange(allocator_samplebuffer_samplerange_samplebufferout_)~50fd48.md) — Creates a sample buffer that contains a range of samples from an existing sample buffer.

### Determining Readiness

- [`CMSampleBufferDataIsReady(_:)`](cmsamplebufferdataisready(__)~826b9b.md) — Returns a Boolean value that indicates whether the sample buffer’s data is ready for use.
- [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) — Marks a sample buffer’s data as ready for use.
- [`CMSampleBufferSetDataFailed(_:status:)`](cmsamplebuffersetdatafailed(__status_)~7d6678.md) — Marks the sample buffer’s data as failed to indicate that it won’t become ready.
- [`CMSampleBufferHasDataFailed(_:statusOut:)`](cmsamplebufferhasdatafailed(__statusout_)~a86c9a.md) — Returns a Boolean value that indicates whether the sample buffer’s data loading request failed.
- [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) — Makes the sample buffer’s data ready for use by invoking its callback to load the data.
- [`CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)`](cmsamplebuffertrackdatareadiness(__samplebuffertotrack_)~adc8d4.md) — Associates a sample buffer’s data readiness with that of another sample buffer.

### Invalidating Sample Buffers

- [`CMSampleBufferSetInvalidateHandler(_:invalidateHandler:)`](cmsamplebuffersetinvalidatehandler(__invalidatehandler_)~17d594.md) — Sets the sample buffer’s invalidation handler.
- [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md) — Invalidates a sample buffer by calling its invalidation callback.
- [`CMSampleBufferIsValid(_:)`](cmsamplebufferisvalid(__)~8ce1c1.md) — Returns a Boolean value that indicates whether a sample buffer is valid.
- [`CMSampleBufferSetInvalidateCallback(_:callback:refcon:)`](cmsamplebuffersetinvalidatecallback(__callback_refcon_)~892688.md) — Sets the sample buffer’s invalidation callback.

### Inspecting Size Information

- [`CMSampleBufferGetNumSamples(_:)`](cmsamplebuffergetnumsamples(__)~f1187b.md) — Returns the number of media samples in a sample buffer.
- [`CMSampleBufferGetTotalSampleSize(_:)`](cmsamplebuffergettotalsamplesize(__)~2c3c39.md) — Returns the total size in bytes of sample data in a sample buffer.
- [`CMSampleBufferGetSampleSize(_:at:)`](cmsamplebuffergetsamplesize(__at_)~95f34b.md) — Returns the size in bytes of a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleSizeArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsamplesizearray(__entrycount_arraytofill_entriesneededout_)~93d4af.md) — Retrieves an array of sample sizes that represents each sample in a sample buffer.

### Inspecting Duration and Timing

- [`CMSampleBufferGetDuration(_:)`](cmsamplebuffergetduration(__)~25f589.md) — Returns the total duration of a sample buffer.
- [`CMSampleBufferGetDecodeTimeStamp(_:)`](cmsamplebuffergetdecodetimestamp(__)~b30e73.md) — Returns the decode timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetPresentationTimeStamp(_:)`](cmsamplebuffergetpresentationtimestamp(__)~1d448d.md) — Returns the presentation timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetOutputDuration(_:)`](cmsamplebuffergetoutputduration(__)~77ee69.md) — Returns the output duration of a sample buffer.
- [`CMSampleBufferGetOutputDecodeTimeStamp(_:)`](cmsamplebuffergetoutputdecodetimestamp(__)~044801.md) — Returns the output decode timestamp of a sample buffer.
- [`CMSampleBufferGetOutputPresentationTimeStamp(_:)`](cmsamplebuffergetoutputpresentationtimestamp(__)~e31d22.md) — Returns the output presentation timestamp of a sample buffer.
- [`CMSampleBufferSetOutputPresentationTimeStamp(_:newValue:)`](cmsamplebuffersetoutputpresentationtimestamp(__newvalue_)~a7d7be.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`CMSampleBufferGetSampleTimingInfo(_:at:timingInfoOut:)`](cmsamplebuffergetsampletiminginfo(__at_timinginfoout_)~c538cd.md) — Retrieves a timing information structure that describes a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~f6dbcb.md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`CMSampleBufferGetOutputSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetoutputsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~fedf9f.md) — Retrieves an array of output timing information structures that represents each sample in a sample buffer.

### Accessing the Format Description

- [`CMSampleBufferGetFormatDescription(_:)`](cmsamplebuffergetformatdescription(__)~cc78ad.md) — Returns the format description of the samples in a sample buffer.

### Modifying Sample Buffers

- [`CMSampleBufferGetDataBuffer(_:)`](cmsamplebuffergetdatabuffer(__)~1ad225.md) — Returns a block buffer that contains the media data.
- [`CMSampleBufferSetDataBuffer(_:newValue:)`](cmsamplebuffersetdatabuffer(__newvalue_)~e6649b.md) — Sets a block buffer of media data on a sample buffer.
- [`CMSampleBufferGetImageBuffer(_:)`](cmsamplebuffergetimagebuffer(__)~8e2642.md) — Returns an image buffer that contains the media data.
- [`CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(_:bufferListSizeNeededOut:bufferListOut:bufferListSize:blockBufferAllocator:blockBufferMemoryAllocator:flags:blockBufferOut:)`](cmsamplebuffergetaudiobufferlistwithretainedblockbuffer(__bufferlistsizeneededout_bufferlistout_bufferlistsize_blockbuff~be7e3b.md) — Returns an audio buffer list that contains the media data.
- [`CMSampleBufferSetDataBufferFromAudioBufferList(_:blockBufferAllocator:blockBufferMemoryAllocator:flags:bufferList:)`](cmsamplebuffersetdatabufferfromaudiobufferlist(__blockbufferallocator_blockbuffermemoryallocator_flags_bufferlist_)~4fa36d.md) — Creates a block buffer that contains a copy of the data from an audio buffer list.
- [`CMSampleBufferCopyPCMDataIntoAudioBufferList(_:at:frameCount:into:)`](cmsamplebuffercopypcmdataintoaudiobufferlist(__at_framecount_into_)~182193.md) — Copies PCM audio data from a sample buffer into an audio buffer list.
- [`CMSampleBufferGetAudioStreamPacketDescriptions(_:allocatedSize:packetDescriptionsOut:packetDescriptionsSizeNeededOut:)`](cmsamplebuffergetaudiostreampacketdescriptions(__allocatedsize_packetdescriptionsout_packetdescriptionssizeneededout_)~f74bbf.md) — Creates an array of audio stream packet descriptions.
- [`CMSampleBufferGetAudioStreamPacketDescriptionsPtr(_:packetDescriptionsPointerOut:sizeOut:)`](cmsamplebuffergetaudiostreampacketdescriptionsptr(__packetdescriptionspointerout_sizeout_)~d92dda.md) — Returns a pointer to a constant array of audio stream packet descriptions.

### Managing Attachments

- [`CMSampleBufferGetSampleAttachmentsArray(_:createIfNecessary:)`](cmsamplebuffergetsampleattachmentsarray(__createifnecessary_)~7c4ff4.md) — Retrieves an array of sample attachment dictionaries that represents each sample in a sample buffer.
- [Sample Attachment Keys](sample-attachment-keys.md) — Keys that specify attachments to individual samples in a buffer.

### Processing Samples

- [`CMSampleBufferCallBlockForEachSample(_:_:)`](cmsamplebuffercallblockforeachsample(____)~b98a73.md) — Calls a block for every individual sample in a sample buffer.
- [`CMSampleBufferCallForEachSample(_:callback:refcon:)`](cmsamplebuffercallforeachsample(__callback_refcon_)~f0e240.md) — Calls a function for every individual sample in a sample buffer.

### Accessing the Type Identifier

- [`CMSampleBufferGetTypeID()`](cmsamplebuffergettypeid().md) — Returns the type identifier of sample buffer objects.

### Data Types

- [`CMSampleBuffer`](cmsamplebuffer.md) — A reference to a buffer of media data.
- [Sample Buffer Flags](sample-buffer-flags.md) — Flags that customize the behavior of framework operations.
- [`CMSampleTimingInfo`](cmsampletiminginfo.md) — A collection of timing information for a sample in a sample buffer.
- [`CMBuffer`](cmbuffer.md) — A reference to a buffer object.
- [`CMBufferGetSizeCallback`](cmbuffergetsizecallback.md) — A client callback that returns a size.
- [`CMItemIndex`](cmitemindex.md) — A datatype that represents an item index.
- [`CMItemCount`](cmitemcount.md) — A datatype that represents an item count.
- [`CMPersistentTrackID`](cmpersistenttrackid.md) — A datatype that represents a persistent track identifier.
- [`CMMuxedStreamType`](cmmuxedstreamtype.md) — A datatype that represents a muxed stream of data.

### Notifications

- [Sample Buffer Notifications](sample-buffer-notifications.md) — Notifications the system posts when processing sample buffer objects.

### Errors

- [Sample Buffer Error Codes](sample-buffer-errors.md) — Errors that occur when processing sample buffer objects.
- [`kCMPersistentTrackID_Invalid`](kcmpersistenttrackid_invalid.md) — Indicates an invalid track ID.

### Functions

- [`CMTimeFoldIntoRange(_:foldRange:)`](cmtimefoldintorange(__foldrange_)~0a4c31.md) — Folds a time into a time range.
- [`CMVideoFormatDescriptionGetHEVCParameterSetAtIndex(_:parameterSetIndex:parameterSetPointerOut:parameterSetSizeOut:parameterSetCountOut:nalUnitHeaderLengthOut:)`](cmvideoformatdescriptiongethevcparametersetatindex(__parametersetindex_parametersetpointerout_parametersetsizeout_parame~77b9cb.md) — Returns a parameter set contained in an HEVC (H.265) format description.

## See Also

### Sample Processing

- [CMBlockBuffer](cmblockbuffer-api.md) — An object the system uses to move blocks of memory through a processing system.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMFormatDescription](cmformatdescription-api.md) — A media format descriptor that describes the samples in a sample buffer.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMMutableDataBlockBuffer`](cmmutabledatablockbuffer.md) — A block buffer that provides read-write access to a range of bytes.
- [`CMReadOnlyDataBlockBuffer`](cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMReadySampleBuffer`](cmreadysamplebuffer.md) — Buffer carrying readily available samples of media data.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
