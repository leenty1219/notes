---
title: "AVCaptureAudioDataOutputSampleBufferDelegate"
path: /documentation/avfoundation/avcaptureaudiodataoutputsamplebufferdelegate
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiodataoutputsamplebufferdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureAudioDataOutputSampleBufferDelegate

*Protocol*

Methods for receiving audio sample data from an audio capture.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
protocol AVCaptureAudioDataOutputSampleBufferDelegate : NSObjectProtocol
```

## Overview

This protocol defines an interface for delegates of an [`AVCaptureAudioDataOutput`](avcaptureaudiodataoutput.md) object to receive captured audio sample buffers.

The delegate of an [`AVCaptureAudioDataOutput`](avcaptureaudiodataoutput.md) object must adopt this protocol. The method in this protocol is optional.

## Topics

### Managing sample buffer behavior

- [`captureOutput(_:didOutput:from:)`](avcaptureaudiodataoutputsamplebufferdelegate/captureoutput(__didoutput_from_)~0082f3.md) — Notifies the delegate that a sample buffer was written.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving captured audio data

- [`setSampleBufferDelegate(_:queue:)`](avcaptureaudiodataoutput/setsamplebufferdelegate(__queue_)~f356dc.md) — Sets the delegate that will accept captured buffers and the dispatch queue on which the delegate will be called.
- [`sampleBufferDelegate`](avcaptureaudiodataoutput/samplebufferdelegate.md) — The capture object’s delegate.
- [`sampleBufferCallbackQueue`](avcaptureaudiodataoutput/samplebuffercallbackqueue.md) — The queue on which delegate callbacks are invoked
