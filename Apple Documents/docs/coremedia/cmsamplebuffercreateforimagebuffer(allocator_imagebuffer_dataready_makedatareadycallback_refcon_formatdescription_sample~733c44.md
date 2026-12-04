---
title: "CMSampleBufferCreateForImageBuffer(allocator:imageBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleTiming:sampleBufferOut:)"
path: /documentation/coremedia/cmsamplebuffercreateforimagebuffer(allocator:imagebuffer:dataready:makedatareadycallback:refcon:formatdescription:sampletiming:samplebufferout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffercreateforimagebuffer(allocator:imagebuffer:dataready:makedatareadycallback:refcon:formatdescription:sampletiming:samplebufferout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferCreateForImageBuffer(allocator:imageBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleTiming:sampleBufferOut:)

*Function*

Creates a sample buffer with an image buffer and a callback to make the data ready for use.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferCreateForImageBuffer(allocator: CFAllocator?, imageBuffer: CVImageBuffer, dataReady: Bool, makeDataReadyCallback: CMSampleBufferMakeDataReadyCallback?, refcon makeDataReadyRefcon: UnsafeMutableRawPointer?, formatDescription: CMVideoFormatDescription, sampleTiming: UnsafePointer<CMSampleTimingInfo>, sampleBufferOut: UnsafeMutablePointer<CMSampleBuffer?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for allocating the `CMSampleBuffer` object. Pass `kCFAllocatorDefault` to use the default allocator.
- `imageBuffer`: `CVImageBuffer` for the media data. This can be a `CVImageBuffer` whose content hasn’t yet been rendered, or a `CVImageBuffer` that already contains the media data (in which case `dataReady` should be true). May not be `NULL`.
- `dataReady`: Indicates whether or not the `CVImageBuffer` already contains the media data.
- `makeDataReadyCallback`: Callback that [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) should call to make the data ready. Can be `NULL`.
- `makeDataReadyRefcon`: Refcon [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) should pass to the callback.
- `formatDescription`: A description of the media data’s format. See discussion above for constraints. May not be `NULL`.
- `sampleTiming`: A `CMSampleTimingInfo` struct that provides the timing information for the media represented by the `CVImageBuffer`.
- `sampleBufferOut`: On output, points to the newly created `CMSampleBuffer` that contains a `CVImageBuffer`.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

Unlike a `CMBlockBuffer` which can reference many samples, a `CVImageBuffer` is defined to reference only one sample; therefore this routine has fewer parameters than `CMSampleBufferCreate`. Sample timing information, which is a vector for `CMSampleBufferCreate`, consists of only one value for this routine. The concept of sample size doesn’t apply to `CVImageBuffers`. As such, [`CMSampleBufferGetSampleSizeArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsamplesizearray(__entrycount_arraytofill_entriesneededout_)~93d4af.md) returns `kCMSampleBufferError_BufferHasNoSampleSizes`, and [`CMSampleBufferGetSampleSize(_:at:)`](cmsamplebuffergetsamplesize(__at_)~95f34b.md) returns 0.

Because `CVImageBuffers` hold visual data, the format description provided is a `CMVideoFormatDescription`. The format description must be consistent with the attributes and formatting information attached to the `CVImageBuffer`. The width, height, and `codecType` must match (for `CVPixelBuffers` the codec type is given by `CVPixelBufferGetPixelFormatType`(pixelBuffer); for other `CVImageBuffers`, the codecType must be 0). The format description extensions must match the image buffer attachments for all the keys in the list returned by `CMVideoFormatDescriptionGetExtensionKeysCommonWithImageBuffers`. If absent in either they must be absent in both.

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
- [`CMAudioSampleBufferCreateWithPacketDescriptions(allocator:dataBuffer:dataReady:makeDataReadyCallback:refcon:formatDescription:sampleCount:presentationTimeStamp:packetDescriptions:sampleBufferOut:)`](cmaudiosamplebuffercreatewithpacketdescriptions(allocator_databuffer_dataready_makedatareadycallback_refcon_formatdescri~93f40c.md) — Creates a sample buffer with packet descriptions and a callback to make the data ready for use.
