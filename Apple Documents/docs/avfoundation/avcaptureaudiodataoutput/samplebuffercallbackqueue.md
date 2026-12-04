---
title: "sampleBufferCallbackQueue"
path: /documentation/avfoundation/avcaptureaudiodataoutput/samplebuffercallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiodataoutput/samplebuffercallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# sampleBufferCallbackQueue

*Instance Property*

The queue on which delegate callbacks are invoked

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var sampleBufferCallbackQueue: dispatch_queue_t? { get }
```

## See Also

### Receiving captured audio data

- [`setSampleBufferDelegate(_:queue:)`](setsamplebufferdelegate(__queue_)~f356dc.md) — Sets the delegate that will accept captured buffers and the dispatch queue on which the delegate will be called.
- [`sampleBufferDelegate`](samplebufferdelegate.md) — The capture object’s delegate.
- [`AVCaptureAudioDataOutputSampleBufferDelegate`](../avcaptureaudiodataoutputsamplebufferdelegate.md) — Methods for receiving audio sample data from an audio capture.
