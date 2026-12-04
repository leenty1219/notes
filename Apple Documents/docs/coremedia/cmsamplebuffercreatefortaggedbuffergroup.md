---
title: "CMSampleBufferCreateForTaggedBufferGroup"
path: /documentation/coremedia/cmsamplebuffercreatefortaggedbuffergroup
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffercreatefortaggedbuffergroup
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMSampleBufferCreateForTaggedBufferGroup

*Function*

Creates a new sample buffer from a tagged buffer group.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern OSStatus CMSampleBufferCreateForTaggedBufferGroup(CFAllocatorRef allocator, CMTaggedBufferGroupRef taggedBufferGroup, CMTime sbufPTS, CMTime sbufDuration, CMTaggedBufferGroupFormatDescriptionRef formatDescription, CMSampleBufferRef*sBufOut);
```

## Parameters

- `allocator`: The allocator to use for the new tag collection. Pass `kCFAllocatorDefault` to use the default global allocator.
- `taggedBufferGroup`: The tagged buffer group to create a new sample buffer from.
- `sbufPTS`: The presentation time, in seconds, for the sample buffer.
- `sbufDuration`: The duration, in seconds, of the sample buffer.
- `formatDescription`: The format description for the tagged buffer group.
- `sBufOut`: The output destination for the new sample buffer.

## Return Value

Returns `0` on success and a value from [Sample Buffer Error Codes](sample-buffer-errors.md) on failure.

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
- [`CMAudioSampleBufferCreateWithPacketDescriptions(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatewithpacketdescriptions(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescri~93f40c.md) — Creates a sample buffer with packet descriptions and a callback to make the data ready for use.
