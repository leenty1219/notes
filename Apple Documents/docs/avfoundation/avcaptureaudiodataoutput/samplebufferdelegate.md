---
title: "sampleBufferDelegate"
path: /documentation/avfoundation/avcaptureaudiodataoutput/samplebufferdelegate
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiodataoutput/samplebufferdelegate
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# sampleBufferDelegate

*Instance Property*

The capture object’s delegate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var sampleBufferDelegate: (any AVCaptureAudioDataOutputSampleBufferDelegate)? { get }
```

## Discussion

You use the delegate to manage incoming data.

## See Also

### Receiving captured audio data

- [`setSampleBufferDelegate(_:queue:)`](setsamplebufferdelegate(__queue_)~f356dc.md) — Sets the delegate that will accept captured buffers and the dispatch queue on which the delegate will be called.
- [`sampleBufferCallbackQueue`](samplebuffercallbackqueue.md) — The queue on which delegate callbacks are invoked
- [`AVCaptureAudioDataOutputSampleBufferDelegate`](../avcaptureaudiodataoutputsamplebufferdelegate.md) — Methods for receiving audio sample data from an audio capture.
