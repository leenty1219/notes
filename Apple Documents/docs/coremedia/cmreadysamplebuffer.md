---
title: "CMReadySampleBuffer"
path: /documentation/coremedia/cmreadysamplebuffer
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMReadySampleBuffer

*Structure*

Buffer carrying readily available samples of media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CMReadySampleBuffer<Content> where Content : CMSampleBuffer.Content
```

## Topics

### Initializers

- [`init(_:)`](cmreadysamplebuffer/init(__)-35rzo~109227.md) — Convert a ready sample buffer to dynamic content.
- [`init(_:)`](cmreadysamplebuffer/init(__)-3rj25~add064.md) — Converts dynamic sample buffer to a marker sample buffer.
- [`init(_:)`](cmreadysamplebuffer/init(__)-3tjyq~c22e1e.md) — Converts dynamic sample buffer to a sample buffer containing pixel buffer.
- [`init(_:)`](cmreadysamplebuffer/init(__)-4j97d~cf1b2d.md) — Converts dynamic sample buffer to a sample buffer containing data buffer.
- [`init(_:)`](cmreadysamplebuffer/init(__)-6uyu8~c5dd0a.md) — Converts dynamic sample buffer to a sample buffer containing tagged buffers.
- [`init(audioDataBuffer:formatDescription:sampleCount:presentationTimeStamp:)`](cmreadysamplebuffer/init(audiodatabuffer_formatdescription_samplecount_presentationtimestamp_)~e41090.md) — Creates a sample buffer carrying audio media data.
- [`init(compressedAudioDataBuffer:formatDescription:presentationTimeStamp:packetDescriptions:)`](cmreadysamplebuffer/init(compressedaudiodatabuffer_formatdescription_presentationtimestamp_packetdescriptions_)~d52596.md) — Creates a sample buffer carrying compressed audio media data.
- [`init(dataBuffer:formatDescription:sampleProperties:)`](cmreadysamplebuffer/init(databuffer_formatdescription_sampleproperties_)~ac316f.md) — Creates a sample buffer with media data.
- [`init(markerAt:duration:)`](cmreadysamplebuffer/init(markerat_duration_)~4aa3eb.md) — Creates a marker-only sample buffer with no payload and no format description.
- [`init(pixelBuffer:formatDescription:presentationTimeStamp:duration:)`](cmreadysamplebuffer/init(pixelbuffer_formatdescription_presentationtimestamp_duration_)~b1f0cd.md) — Creates a sample buffer carrying image buffer.
- [`init(sampleDataReference:formatDescription:sampleProperties:)`](cmreadysamplebuffer/init(sampledatareference_formatdescription_sampleproperties_)~f44f25.md) — Creates a sample buffer with references to sample data.
- [`init(taggedBuffers:formatDescription:presentationTimeStamp:duration:)`](cmreadysamplebuffer/init(taggedbuffers_formatdescription_presentationtimestamp_duration_)~9b141c.md) — Creates a sample buffer carrying tagged buffers.
- [`init(unsafeBuffer:)`](cmreadysamplebuffer/init(unsafebuffer_)~32025e.md) — Create a ready sample buffer with dynamic content from an existing sample buffer.
- [`init(unsafeMarkerOnlySampleBuffer:)`](cmreadysamplebuffer/init(unsafemarkeronlysamplebuffer_)~4d752b.md) — Create a ready sample buffer with marker content from an existing sample buffer.
- [`init(unsafeSampleDataReferenceBuffer:)`](cmreadysamplebuffer/init(unsafesampledatareferencebuffer_)~3e384b.md) — Create a ready sample buffer with data reference content from an existing sample buffer.
- [`init(unsafeWithDataBuffer:)`](cmreadysamplebuffer/init(unsafewithdatabuffer_)~9b2cbb.md) — Creates a ready sample buffer with data buffer content from an existing sample buffer.
- [`init(unsafeWithPixelBuffer:)`](cmreadysamplebuffer/init(unsafewithpixelbuffer_)~68a386.md) — Creates a ready sample buffer with pixel buffer content from an existing sample buffer.
- [`init(unsafeWithTaggedBuffers:)`](cmreadysamplebuffer/init(unsafewithtaggedbuffers_)~0c855c.md) — Create a ready sample buffer with tagged buffers content from an existing sample buffer.

### Instance Properties

- [`attachments`](cmreadysamplebuffer/attachments-swift.property.md)
- [`audioStreamPacketDescriptions`](cmreadysamplebuffer/audiostreampacketdescriptions.md)
- [`content`](cmreadysamplebuffer/content-12bds.md) — Payload containing the samples.
- [`content`](cmreadysamplebuffer/content-14qb7.md) — Payload containing the samples.
- [`content`](cmreadysamplebuffer/content-4peot.md) — Payload containing the samples.
- [`content`](cmreadysamplebuffer/content-5fko2.md) — Payload containing the samples.
- [`content`](cmreadysamplebuffer/content-6ihvr.md) — Payload containing the samples.
- [`contentType`](cmreadysamplebuffer/contenttype.md) — Type of the content carried by this sample buffer
- [`decodeTimeStamp`](cmreadysamplebuffer/decodetimestamp.md) — Numerically earliest sample decode timestamp in the sample buffer.
- [`duration`](cmreadysamplebuffer/duration-2ssr4.md) — The unmodified sum of the durations of all samples in the sample buffer.
- [`duration`](cmreadysamplebuffer/duration-54778.md) — Duration of the sample buffer.
- [`duration`](cmreadysamplebuffer/duration-94fnq.md) — Duration of the sample buffer.
- [`duration`](cmreadysamplebuffer/duration-9lx3g.md) — Duration of the sample buffer.
- [`formatDescription`](cmreadysamplebuffer/formatdescription-6rp0o.md) — The format description of the samples in the sample buffer.
- [`formatDescription`](cmreadysamplebuffer/formatdescription-9i48t.md) — The format description of the samples in the sample buffer.
- [`markerTimeStamp`](cmreadysamplebuffer/markertimestamp.md) — Presentation timestamp of the sample buffer.
- [`outputDecodeTimeStamp`](cmreadysamplebuffer/outputdecodetimestamp.md) — The output decode timestamp of the sample buffer.
- [`outputDuration`](cmreadysamplebuffer/outputduration.md) — The output duration of the sample buffer.
- [`outputPresentationTimeStamp`](cmreadysamplebuffer/outputpresentationtimestamp.md) — The output presentation timestamp of the sample buffer.
- [`outputSampleTimings`](cmreadysamplebuffer/outputsampletimings.md) — Output timing information of each sample in the sample buffer.
- [`presentationTimeStamp`](cmreadysamplebuffer/presentationtimestamp-19vwq.md) — Presentation timestamp of the sample buffer.
- [`presentationTimeStamp`](cmreadysamplebuffer/presentationtimestamp-266ka.md) — Presentation timestamp of the sample buffer.
- [`presentationTimeStamp`](cmreadysamplebuffer/presentationtimestamp-7ea7z.md) — Numerically earliest sample presentation timestamp in the sample buffer.
- [`sampleAttachments`](cmreadysamplebuffer/sampleattachments-8g6nm.md) — Attachments for the sample in this buffer.
- [`sampleAttachments`](cmreadysamplebuffer/sampleattachments-9g3d5.md) — Attachments for the sample in this buffer.
- [`sampleCount`](cmreadysamplebuffer/samplecount.md) — Number of samples in the sample buffer.
- [`sampleProperties`](cmreadysamplebuffer/sampleproperties.md) — Information about the samples in the sample buffer.
- [`totalSampleSize`](cmreadysamplebuffer/totalsamplesize.md) — Total size in bytes of all samples in the sample buffer.

### Instance Methods

- [`attach(contentKey:)`](cmreadysamplebuffer/attach(contentkey_)~453c2b.md) — Attaches an AVContentKey to a CMReadySampleBuffer for the purpose of content decryption. The client is expected to attach AVContentKeys to CMReadySampleBuffers that have been created by the client for enqueueing with AVSampleBufferDispla...
- [`copyPCMData(fromRange:into:)`](cmreadysamplebuffer/copypcmdata(fromrange_into_)~8f298f.md) — Copies PCM audio data from the sample buffer into a pre-allocated `AudioBufferList`.
- [`splitSamples()`](cmreadysamplebuffer/splitsamples().md) — Split sample buffer into a smaller representation, ideally carrying a single sample per resulting sample buffer.
- [`withUnsafeSampleBuffer(_:)`](cmreadysamplebuffer/withunsafesamplebuffer(__)~0f0dc2.md) — Access the underlying CMSampleBuffer instance.

### Type Aliases

- [`CMReadySampleBuffer.Attachments`](cmreadysamplebuffer/attachments-swift.typealias.md)

## Relationships

### Conforms To

- [`AVAssetReaderOutput.SupportedPayload`](../avfoundation/avassetreaderoutput/supportedpayload.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sample Processing

- [CMSampleBuffer](cmsamplebuffer-api.md) — An object that contains zero or more media samples of a uniform media type.
- [CMBlockBuffer](cmblockbuffer-api.md) — An object the system uses to move blocks of memory through a processing system.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMFormatDescription](cmformatdescription-api.md) — A media format descriptor that describes the samples in a sample buffer.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMMutableDataBlockBuffer`](cmmutabledatablockbuffer.md) — A block buffer that provides read-write access to a range of bytes.
- [`CMReadOnlyDataBlockBuffer`](cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
