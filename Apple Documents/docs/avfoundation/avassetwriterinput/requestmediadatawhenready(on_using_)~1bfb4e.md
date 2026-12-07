---
title: "requestMediaDataWhenReady(on:using:)"
path: /documentation/avfoundation/avassetwriterinput/requestmediadatawhenready(on:using:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/requestmediadatawhenready(on:using:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# requestMediaDataWhenReady(on:using:)

*Instance Method*

Tells the input to request media data, at its convenience, to write to the output file.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func requestMediaDataWhenReady(on queue: dispatch_queue_t, using block: @escaping @Sendable () -> Void)
```

## Parameters

- `queue`: The queue on which the system invokes the callback.
- `block`: A callback that the input invokes to retrieve additional media data.

## Discussion

Use this method when working with pull-style buffer sources, such as an [`AVAssetReaderOutput`](../avassetreaderoutput.md). The callback you provide appends media data to the input until its [`isReadyForMoreMediaData`](isreadyformoremediadata.md) property becomes [`false`](../../swift/false.md), or when there’s no more media data to process (at which point you may mark the input as finished by calling its [`markAsFinished()`](markasfinished().md) method). If you don’t mark the input as finished, after the input processes the media data and becomes ready for more, it invokes the callback again to append more data. The example below shows a typical callback implementation.

```swift
let serialQueue = DispatchQueue(label: "RequestMedia")
assetWriterInput?.requestMediaDataWhenReady(on: serialQueue) { [weak self] in
    guard let self = self,
          let assetWriterInput = self.assetWriterInput else { return }
    while self.assetWriterInput!.isReadyForMoreMediaData {
        // Copy the next sample buffer from your source media.
        guard let nextSampleBuffer = copyNextSampleBufferToWrite() else {
            // Mark the input as finished.
            self.assetWriterInput!.markAsFinished()
            break
        }
        // Append the sample buffer to the input.
        self.assetWriterInput!.append(nextSampleBuffer)
    }      
}
```

When working with push-style sources, such as an [`AVCaptureAudioDataOutput`](../avcaptureaudiodataoutput.md) or [`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md), append buffers directly to the asset writer input when you receive them using its [`append(_:)`](append(__)~1fd0af.md) method. Using this method helps avoid having to queue up buffers in between the buffer source and the asset writer input.

## See Also

### Appending media samples

- [`expectsMediaDataInRealTime`](expectsmediadatainrealtime.md) — A Boolean value that indicates whether the input tailors its processing for real-time sources. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the input is ready to accept media data. *(deprecated)*
- [`append(_:)`](append(__)~1fd0af.md) — Appends a sample buffer to an input to write to the output file. *(deprecated)*
- [`markAsFinished()`](markasfinished().md) — Marks the input as finished to indicate that you’re done appending samples to it.
- [`AVAssetWriterInput.SampleBufferReceiver`](samplebufferreceiver.md) — Provides an interface for writing sample buffers to an input.
- [`AVAssetWriterInput.PixelBufferReceiver`](pixelbufferreceiver.md) — Provides an interface for writing pixel buffers to an input.
- [`AVAssetWriterInput.TaggedPixelBufferGroupReceiver`](taggedpixelbuffergroupreceiver.md) — Provides an interface for writing tagged pixel buffers to an input.
- [`AVAssetWriterInput.MetadataReceiver`](metadatareceiver.md) — Provides an interface for writing timed metadata groups to an input.
- [`AVAssetWriterInput.CaptionReceiver`](captionreceiver.md) — Provides an interface for writing caption data to an input.
