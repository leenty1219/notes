---
title: "append(_:)"
path: /documentation/avfoundation/avassetwriterinput/append(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/append(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# append(_:)

*Instance Method*

Appends a sample buffer to an input to write to the output file.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func append(_ sampleBuffer: CMSampleBuffer) -> Bool
```

## Parameters

- `sampleBuffer`: The sample buffer to append.

## Return Value

[`true`](../../swift/true.md) if the input successfully appends the sample buffer; otherwise, [`false`](../../swift/false.md).

## Discussion

Order the samples you append according to storage requirements. For example, if you’re working with sample buffers containing compressed video, order and append them according to their decode timestamp. The system uses the timing information in the sample buffer relative to the time you set in the call to [`startSession(atSourceTime:)`](../avassetwriter/startsession(atsourcetime_)~671ab2.md) to determine the timing of samples in the output file.

If this method returns [`false`](../../swift/false.md), check the value of the asset writer’s [`status`](../avassetwriter/status-swift.property.md) property to determine whether the writing operation’s status is complete, failed, or canceled. If the status is [`AVAssetWriter.Status.failed`](../avassetwriter/status-swift.enum/failed.md), the asset writer’s [`error`](../avassetwriter/error.md) property contains an error object that describes the failure.

> **Important**
>
>  Don’t modify the sample buffer or its contents after you’ve passed it to this method.

## See Also

### Appending media samples

- [`expectsMediaDataInRealTime`](expectsmediadatainrealtime.md) — A Boolean value that indicates whether the input tailors its processing for real-time sources. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the input is ready to accept media data. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the input to request media data, at its convenience, to write to the output file. *(deprecated)*
- [`markAsFinished()`](markasfinished().md) — Marks the input as finished to indicate that you’re done appending samples to it.
- [`AVAssetWriterInput.SampleBufferReceiver`](samplebufferreceiver.md) — Provides an interface for writing sample buffers to an input.
- [`AVAssetWriterInput.PixelBufferReceiver`](pixelbufferreceiver.md) — Provides an interface for writing pixel buffers to an input.
- [`AVAssetWriterInput.TaggedPixelBufferGroupReceiver`](taggedpixelbuffergroupreceiver.md) — Provides an interface for writing tagged pixel buffers to an input.
- [`AVAssetWriterInput.MetadataReceiver`](metadatareceiver.md) — Provides an interface for writing timed metadata groups to an input.
- [`AVAssetWriterInput.CaptionReceiver`](captionreceiver.md) — Provides an interface for writing caption data to an input.
