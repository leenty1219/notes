---
title: "CMAudioSampleBufferCreateWithPacketDescriptions(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)"
path: /documentation/coremedia/cmaudiosamplebuffercreatewithpacketdescriptions(allocator:databuffer:dataready:makedatareadycallback:refcon:formatdescription:samplecount:presentationtimestamp:packetdescriptions:samplebufferout:)
url: https://developer.apple.com/documentation/coremedia/cmaudiosamplebuffercreatewithpacketdescriptions(allocator:databuffer:dataready:makedatareadycallback:refcon:formatdescription:samplecount:presentationtimestamp:packetdescriptions:samplebufferout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAudioSampleBufferCreateWithPacketDescriptions(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)

*Function*

Creates a sample buffer with packet descriptions and a callback to make the data ready for use.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMAudioSampleBufferCreateWithPacketDescriptions(allocator: CFAllocator?, dataBuffer: CMBlockBuffer?, dataReady: Bool, makeDataReadyCallback: CMSampleBufferMakeDataReadyCallback?, refcon makeDataReadyRefcon: UnsafeMutableRawPointer?, formatDescription: CMFormatDescription, sampleCount numSamples: CMItemCount, presentationTimeStamp: CMTime, packetDescriptions: UnsafePointer<AudioStreamPacketDescription>?, sampleBufferOut: UnsafeMutablePointer<CMSampleBuffer?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for allocating the `CMSampleBuffer` object. Pass `kCFAllocatorDefault` to use the default allocator.
- `dataBuffer`: `CMBlockBuffer` for the media data. This can be `NULL`, a `CMBlockBuffer` with no backing memory, a `CMBlockBuffer` with backing memory but no data yet, or a `CMBlockBuffer` that already contains the media data. If `CMBlockBuffer` contains the media data, `dataReady` should be `true`.
- `dataReady`: Indicates whether or not the `BlockBuffer` already contains the media data.
- `makeDataReadyCallback`: Callback that `CMSampleBufferMakeDataReady` should call to make the data ready. Can be `NULL`.
- `makeDataReadyRefcon`: The reference constant, [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md), that this function should pass to the callback.
- `formatDescription`: A description of the media data’s format. Can’t be `NULL`.
- `numSamples`: Number of samples in the `CMSampleBuffer`. Must not be 0.
- `presentationTimeStamp`: Timestamp of the first sample in the buffer. Must be a numeric `CMTime`.
- `packetDescriptions`: Array of `packetDescriptions`, one for each of `numSamples`. May be `NULL` if the samples are known to have a constant number of frames per packet and a constant size.
- `sampleBufferOut`: On output, points to the newly created `CMSampleBuffer`.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

Provides an optimization over `CMSampleBufferCreate`() when the caller already has `packetDescriptions` for the audio data. This routine uses the packetDescriptions to create the sizing and timing arrays required to make the sample buffer if necessary.

## Topics

### Callbacks

- [`CMSampleBufferMakeDataReadyCallback`](cmsamplebuffermakedatareadycallback.md) — Client callback called by [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md).

## See Also

### Creating Sample Buffers

- [`CMSampleBufferCreateReady(allocator:dataBuffer:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)`](cmsamplebuffercreateready(allocator_databuffer_formatdescription_samplecount_sampletimingentrycount_sampletimingarray_sa~ead9bb.md) — Creates a sample buffer with media data.
- [`CMSampleBufferCreateReadyWithImageBuffer(allocator:imageBuffer:formatDescription:sampleTiming:sampleBufferOut:)`](cmsamplebuffercreatereadywithimagebuffer(allocator_imagebuffer_formatdescription_sampletiming_samplebufferout_)~91ea61.md) — Creates a sample buffer with image data.
- [`CMAudioSampleBufferCreateReadyWithPacketDescriptions(allocator:dataBuffer:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatereadywithpacketdescriptions(allocator_databuffer_formatdescription_samplecount_presentationtime~52f4aa.md) — Creates a sample buffer with packet descriptions.
- [`CMSampleBufferCreateWithMakeDataReadyHandler(_:_:_:_:_:_:_:_:_:_:_:)`](cmsamplebuffercreatewithmakedatareadyhandler(______________________)~e81e1a.md) — Creates a sample buffer with a handler to make the data ready for use.
- [`CMSampleBufferCreateForImageBufferWithMakeDataReadyHandler(_:_:_:_:_:_:_:)`](cmsamplebuffercreateforimagebufferwithmakedatareadyhandler(______________)~308032.md) — Creates a sample buffer with an image buffer and a handler to make the data ready for use.
- [`CMAudioSampleBufferCreateWithPacketDescriptionsAndMakeDataReadyHandler(_:_:_:_:_:_:_:_:_:)`](cmaudiosamplebuffercreatewithpacketdescriptionsandmakedatareadyhandler(__________________)~02be19.md) — Creates a sample buffer with packet descriptions and a handler to make the data ready for use.
- [`CMSampleBufferCreate(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:sampleTimingEntryCount:sampleTimingArray:sampleSizeEntryCount:sampleSizeArray:sampleBufferOut:)`](cmsamplebuffercreate(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescription_samplecount_sampletim~2729f5.md) — Creates a sample buffer with a callback to make the data ready for use.
- [`CMSampleBufferCreateForImageBuffer(allocator:imageBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleTiming:sampleBufferOut:)`](cmsamplebuffercreateforimagebuffer(allocator_imagebuffer_dataready_makedatareadycallback_refcon_formatdescription_sample~733c44.md) — Creates a sample buffer with an image buffer and a callback to make the data ready for use.
