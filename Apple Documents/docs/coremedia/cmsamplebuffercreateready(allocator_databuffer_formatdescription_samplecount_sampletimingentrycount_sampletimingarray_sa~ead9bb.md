---
title: "CMSampleBufferCreateReady(allocator:dataBuffer:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)"
path: /documentation/coremedia/cmsamplebuffercreateready(allocator:databuffer:formatdescription:samplecount:sampletimingentrycount:sampletimingarray:samplesizeentrycount:samplesizearray:samplebufferout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffercreateready(allocator:databuffer:formatdescription:samplecount:sampletimingentrycount:sampletimingarray:samplesizeentrycount:samplesizearray:samplebufferout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferCreateReady(allocator:dataBuffer:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)

*Function*

Creates a sample buffer with media data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferCreateReady(allocator: CFAllocator?, dataBuffer: CMBlockBuffer?, formatDescription: CMFormatDescription?, sampleCount numSamples: CMItemCount, sampleTimingEntryCount numSampleTimingEntries: CMItemCount, sampleTimingArray: UnsafePointer<CMSampleTimingInfo>?, sampleSizeEntryCount numSampleSizeEntries: CMItemCount, sampleSizeArray: UnsafePointer<Int>?, sampleBufferOut: UnsafeMutablePointer<CMSampleBuffer?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for allocating the `CMSampleBuffer` object. Pass `kCFAllocatorDefault` to use the default allocator.
- `dataBuffer`: `CMBlockBuffer` that already contains the media data. Must not be `NULL`.
- `formatDescription`: A description of the media data’s format. Can be `NULL`.
- `numSamples`: Number of samples in the `CMSampleBuffer`. Can be 0.
- `numSampleTimingEntries`: Number of entries in sampleTimingArray. Must be 0, 1, or `numSamples`.
- `sampleTimingArray`: Array of `CMSampleTimingInfo` structs, one struct per sample. If all samples have the same duration and are in presentation order, you can pass a single `CMSampleTimingInfo` struct with duration set to the duration of one sample, `presentationTimeStamp` set to the presentation time of the numerically earliest sample, and `decodeTimeStamp` set to `kCMTimeInvalid`. The behavior is undefined if samples in a `CMSampleBuffer` (or even in multiple buffers in the same stream) have the same `presentationTimeStamp`. Can be `NULL`.
- `numSampleSizeEntries`: Number of entries in `sampleSizeArray`. Must be 0, 1, or `numSamples`.
- `sampleSizeArray`: Array of size entries, one entry per sample. If all samples have the same size, you can pass a single size entry containing the size of one sample. Can be `NULL`.

  Must be `NULL` if the samples are non-contiguous in the buffer (eg. non-interleaved audio, where the channel values for a single sample are scattered through the buffer).
- `sampleBufferOut`: Returned newly created `CMSampleBuffer`.

## Discussion

This function is identical to [`CMSampleBufferCreate(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)`](cmsamplebuffercreate(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescription_samplecount_sampletim~2729f5.md) except that `dataReady` is always `true`, and so no `makeDataReadyCallback` or `refcon` needs to be passed.

## See Also

### Creating Sample Buffers

- [`CMSampleBufferCreateReadyWithImageBuffer(allocator:imageBuffer:formatDescription:sampleTiming:sampleBufferOut:)`](cmsamplebuffercreatereadywithimagebuffer(allocator_imagebuffer_formatdescription_sampletiming_samplebufferout_)~91ea61.md) — Creates a sample buffer with image data.
- [`CMAudioSampleBufferCreateReadyWithPacketDescriptions(allocator:dataBuffer:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatereadywithpacketdescriptions(allocator_databuffer_formatdescription_samplecount_presentationtime~52f4aa.md) — Creates a sample buffer with packet descriptions.
- [`CMSampleBufferCreateWithMakeDataReadyHandler(_:_:_:_:_:_:_:_:_:_:_:)`](cmsamplebuffercreatewithmakedatareadyhandler(______________________)~e81e1a.md) — Creates a sample buffer with a handler to make the data ready for use.
- [`CMSampleBufferCreateForImageBufferWithMakeDataReadyHandler(_:_:_:_:_:_:_:)`](cmsamplebuffercreateforimagebufferwithmakedatareadyhandler(______________)~308032.md) — Creates a sample buffer with an image buffer and a handler to make the data ready for use.
- [`CMAudioSampleBufferCreateWithPacketDescriptionsAndMakeDataReadyHandler(_:_:_:_:_:_:_:_:_:)`](cmaudiosamplebuffercreatewithpacketdescriptionsandmakedatareadyhandler(__________________)~02be19.md) — Creates a sample buffer with packet descriptions and a handler to make the data ready for use.
- [`CMSampleBufferCreate(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)`](cmsamplebuffercreate(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescription_samplecount_sampletim~2729f5.md) — Creates a sample buffer with a callback to make the data ready for use.
- [`CMSampleBufferCreateForImageBuffer(allocator:imageBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleTiming:sampleBufferOut:)`](cmsamplebuffercreateforimagebuffer(allocator_imagebuffer_dataready_makedatareadycallback_refcon_formatdescription_sample~733c44.md) — Creates a sample buffer with an image buffer and a callback to make the data ready for use.
- [`CMAudioSampleBufferCreateWithPacketDescriptions(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatewithpacketdescriptions(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescri~93f40c.md) — Creates a sample buffer with packet descriptions and a callback to make the data ready for use.
