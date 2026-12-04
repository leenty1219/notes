---
title: "AVCaptureSpatialAudioMetadataSampleGenerator"
path: /documentation/avfoundation/avcapturespatialaudiometadatasamplegenerator
url: https://developer.apple.com/documentation/avfoundation/avcapturespatialaudiometadatasamplegenerator
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVCaptureSpatialAudioMetadataSampleGenerator

*Class*

An interface for generating a spatial audio timed metadata sample.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class AVCaptureSpatialAudioMetadataSampleGenerator
```

## Topics

### Analyzing audio samples

- [`analyzeAudioSample(_:)`](avcapturespatialaudiometadatasamplegenerator/analyzeaudiosample(__)~9b1f85.md) — Analyzes the provided audio sample buffer for its contribution to the spatial audio timed metadata value.
- [`newTimedMetadataSampleBufferAndResetAnalyzer()`](avcapturespatialaudiometadatasamplegenerator/newtimedmetadatasamplebufferandresetanalyzer().md) — Creates a sample buffer containing a spatial audio timed metadata sample computed from all analyzed audio buffers, and resets the analyzer to its initial state.
- [`timedMetadataSampleBufferFormatDescription`](avcapturespatialaudiometadatasamplegenerator/timedmetadatasamplebufferformatdescription.md) — Returns the format description of the sample buffer returned from the [`newTimedMetadataSampleBufferAndResetAnalyzer()`](avcapturespatialaudiometadatasamplegenerator/newtimedmetadatasamplebufferandresetanalyzer().md) method.
- [`resetAnalyzer()`](avcapturespatialaudiometadatasamplegenerator/resetanalyzer().md) — Calling this method resets the analyzer to its initial state so that a new run of audio sample buffers can be analyzed.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`AVCaptureAudioDataOutput`](avcaptureaudiodataoutput.md) — A capture output that records audio and provides access to audio sample buffers as they are recorded.
