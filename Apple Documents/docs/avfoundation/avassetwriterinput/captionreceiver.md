---
title: "AVAssetWriterInput.CaptionReceiver"
path: /documentation/avfoundation/avassetwriterinput/captionreceiver
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/captionreceiver
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# AVAssetWriterInput.CaptionReceiver

*Class*

Provides an interface for writing caption data to an input.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
class CaptionReceiver
```

## Topics

### Appending captions

- [`append(_:)`](captionreceiver/append(__)-4opbd~fd57b8.md) — Suspends until the input is ready for more media data, then appends the caption group.
- [`append(_:)`](captionreceiver/append(__)-4wpi2~7bd23e.md) — Suspends until the input is ready for more media data, then appends the caption.
- [`appendImmediately(_:)`](captionreceiver/appendimmediately(__)-7q21r~b52827.md) — Appends the caption group synchronously if the input is ready for more media data.
- [`appendImmediately(_:)`](captionreceiver/appendimmediately(__)-9uy14~d5ed59.md) — Appends the caption synchronously if the input is ready for more media data.
- [`finish()`](captionreceiver/finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.

## See Also

### Appending media samples

- [`expectsMediaDataInRealTime`](expectsmediadatainrealtime.md) — A Boolean value that indicates whether the input tailors its processing for real-time sources. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the input is ready to accept media data. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the input to request media data, at its convenience, to write to the output file. *(deprecated)*
- [`append(_:)`](append(__)~1fd0af.md) — Appends a sample buffer to an input to write to the output file. *(deprecated)*
- [`markAsFinished()`](markasfinished().md) — Marks the input as finished to indicate that you’re done appending samples to it.
- [`AVAssetWriterInput.SampleBufferReceiver`](samplebufferreceiver.md) — Provides an interface for writing sample buffers to an input.
- [`AVAssetWriterInput.PixelBufferReceiver`](pixelbufferreceiver.md) — Provides an interface for writing pixel buffers to an input.
- [`AVAssetWriterInput.TaggedPixelBufferGroupReceiver`](taggedpixelbuffergroupreceiver.md) — Provides an interface for writing tagged pixel buffers to an input.
- [`AVAssetWriterInput.MetadataReceiver`](metadatareceiver.md) — Provides an interface for writing timed metadata groups to an input.
