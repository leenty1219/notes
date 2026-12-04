---
title: "AVCaptureAudioDataOutput"
path: /documentation/avfoundation/avcaptureaudiodataoutput
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiodataoutput
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureAudioDataOutput

*Class*

A capture output that records audio and provides access to audio sample buffers as they are recorded.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
class AVCaptureAudioDataOutput
```

## Topics

### Creating an audio capture output

- [`init()`](avcaptureaudiodataoutput/init().md) — Creates an instance of audio data output.

### Configuring audio capture

- [`audioSettings`](avcaptureaudiodataoutput/audiosettings.md) — The settings used to decode or re-encode audio before it’s output.
- [`recommendedAudioSettingsForAssetWriter(writingTo:)`](avcaptureaudiodataoutput/recommendedaudiosettingsforassetwriter(writingto_)~516df5.md) — Specifies the recommended settings for use with an `AVAssetWriterInput`.
- [`spatialAudioChannelLayoutTag`](avcaptureaudiodataoutput/spatialaudiochannellayouttag.md) — The audio channel layout tag of the audio sample buffers produced by the audio data output.

### Receiving captured audio data

- [`setSampleBufferDelegate(_:queue:)`](avcaptureaudiodataoutput/setsamplebufferdelegate(__queue_)~f356dc.md) — Sets the delegate that will accept captured buffers and the dispatch queue on which the delegate will be called.
- [`sampleBufferDelegate`](avcaptureaudiodataoutput/samplebufferdelegate.md) — The capture object’s delegate.
- [`sampleBufferCallbackQueue`](avcaptureaudiodataoutput/samplebuffercallbackqueue.md) — The queue on which delegate callbacks are invoked
- [`AVCaptureAudioDataOutputSampleBufferDelegate`](avcaptureaudiodataoutputsamplebufferdelegate.md) — Methods for receiving audio sample data from an audio capture.

## Relationships

### Inherits From

- [`AVCaptureOutput`](avcaptureoutput.md) — An abstract superclass for objects that provide media output destinations for a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Stream capture

- [Capturing Spatial Audio in your iOS app](capturing-spatial-audio-in-your-ios-app.md) — Enhance your app’s audio recording capabilities by supporting Spatial Audio capture.
- [`AVCaptureVideoDataOutput`](avcapturevideodataoutput.md) — A capture output that records video and provides access to video frames for processing.
- [`AVCaptureSpatialAudioMetadataSampleGenerator`](avcapturespatialaudiometadatasamplegenerator.md) — An interface for generating a spatial audio timed metadata sample.
