---
title: "sampleBufferDelegate"
path: /documentation/avfoundation/avcapturevideodataoutput/samplebufferdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/samplebufferdelegate
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# sampleBufferDelegate

*Instance Property*

The capture object’s delegate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var sampleBufferDelegate: (any AVCaptureVideoDataOutputSampleBufferDelegate)? { get }
```

## Discussion

The delegate receives sample buffers after they are captured.

You set the delegate using [`setSampleBufferDelegate(_:queue:)`](setsamplebufferdelegate(__queue_)~f356dc.md).

## See Also

### Receiving captured video data

- [`setSampleBufferDelegate(_:queue:)`](setsamplebufferdelegate(__queue_)~f356dc.md) — Sets the sample buffer delegate and the queue for invoking callbacks.
- [`sampleBufferCallbackQueue`](samplebuffercallbackqueue.md) — The queue on which the system invokes delegate callbacks.
- [`AVCaptureVideoDataOutputSampleBufferDelegate`](../avcapturevideodataoutputsamplebufferdelegate.md) — Methods for receiving sample buffers from, and monitoring the status of, a video data output.
