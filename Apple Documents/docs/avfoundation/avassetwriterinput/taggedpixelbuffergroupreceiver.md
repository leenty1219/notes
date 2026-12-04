---
title: "AVAssetWriterInput.TaggedPixelBufferGroupReceiver"
path: /documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# AVAssetWriterInput.TaggedPixelBufferGroupReceiver

*Class*

Provides an interface for writing tagged pixel buffers to an input.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
class TaggedPixelBufferGroupReceiver
```

## Topics

### Appending tagged buffers

- [`append(_:with:)`](taggedpixelbuffergroupreceiver/append(__with_)~c843b7.md) — Suspends until the input is ready for more media data, then appends the tagged pixel buffers.
- [`appendImmediately(_:with:)`](taggedpixelbuffergroupreceiver/appendimmediately(__with_)~69b6db.md) — Appends the tagged pixel buffers synchronously if the input is ready for more media data.
- [`finish()`](taggedpixelbuffergroupreceiver/finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.

### Accessing the pixel buffer pool

- [`pixelBufferPool`](taggedpixelbuffergroupreceiver/pixelbufferpool.md) — A pixel buffer pool that will vend and efficiently recycle pixel buffer objects that can be appended to the receiver.
- [`sourcePixelBufferAttributes`](taggedpixelbuffergroupreceiver/sourcepixelbufferattributes.md) — The pixel buffer attributes of pixel buffers that will be vended by the receiver’s pixel buffer pool.

## See Also

### Appending media samples

- [`expectsMediaDataInRealTime`](expectsmediadatainrealtime.md) — A Boolean value that indicates whether the input tailors its processing for real-time sources. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the input is ready to accept media data. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the input to request media data, at its convenience, to write to the output file. *(deprecated)*
- [`append(_:)`](append(__)~1fd0af.md) — Appends a sample buffer to an input to write to the output file. *(deprecated)*
- [`markAsFinished()`](markasfinished().md) — Marks the input as finished to indicate that you’re done appending samples to it.
- [`AVAssetWriterInput.SampleBufferReceiver`](samplebufferreceiver.md) — Provides an interface for writing sample buffers to an input.
- [`AVAssetWriterInput.PixelBufferReceiver`](pixelbufferreceiver.md) — Provides an interface for writing pixel buffers to an input.
- [`AVAssetWriterInput.MetadataReceiver`](metadatareceiver.md) — Provides an interface for writing timed metadata groups to an input.
- [`AVAssetWriterInput.CaptionReceiver`](captionreceiver.md) — Provides an interface for writing caption data to an input.
