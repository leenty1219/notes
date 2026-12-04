---
title: "expectsMediaDataInRealTime"
path: /documentation/avfoundation/avassetwriterinput/expectsmediadatainrealtime
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/expectsmediadatainrealtime
kind: property
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# expectsMediaDataInRealTime

*Instance Property*

A Boolean value that indicates whether the input tailors its processing for real-time sources.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var expectsMediaDataInRealTime: Bool { get set }
```

## Discussion

Set this value to [`true`](../../swift/true.md) if your app appends media data to the input from a real-time source, such as an [`AVCaptureOutput`](../avcaptureoutput.md). Setting a [`true`](../../swift/true.md) value optimizes the input for real-time usage so it accurately calculates the state of its [`isReadyForMoreMediaData`](isreadyformoremediadata.md) property value.

You can’t set this value after writing starts.

> **Important**
>
>  To ensure optimal behavior, don’t set the value of this property and [`performsMultiPassEncodingIfSupported`](performsmultipassencodingifsupported.md) to [`true`](../../swift/true.md) at the same time.

## See Also

### Appending media samples

- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the input is ready to accept media data. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the input to request media data, at its convenience, to write to the output file. *(deprecated)*
- [`append(_:)`](append(__)~1fd0af.md) — Appends a sample buffer to an input to write to the output file. *(deprecated)*
- [`markAsFinished()`](markasfinished().md) — Marks the input as finished to indicate that you’re done appending samples to it.
- [`AVAssetWriterInput.SampleBufferReceiver`](samplebufferreceiver.md) — Provides an interface for writing sample buffers to an input.
- [`AVAssetWriterInput.PixelBufferReceiver`](pixelbufferreceiver.md) — Provides an interface for writing pixel buffers to an input.
- [`AVAssetWriterInput.TaggedPixelBufferGroupReceiver`](taggedpixelbuffergroupreceiver.md) — Provides an interface for writing tagged pixel buffers to an input.
- [`AVAssetWriterInput.MetadataReceiver`](metadatareceiver.md) — Provides an interface for writing timed metadata groups to an input.
- [`AVAssetWriterInput.CaptionReceiver`](captionreceiver.md) — Provides an interface for writing caption data to an input.
