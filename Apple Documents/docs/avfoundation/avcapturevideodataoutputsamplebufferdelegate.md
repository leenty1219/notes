---
title: "AVCaptureVideoDataOutputSampleBufferDelegate"
path: /documentation/avfoundation/avcapturevideodataoutputsamplebufferdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutputsamplebufferdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureVideoDataOutputSampleBufferDelegate

*Protocol*

Methods for receiving sample buffers from, and monitoring the status of, a video data output.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
protocol AVCaptureVideoDataOutputSampleBufferDelegate : NSObjectProtocol
```

## Overview

This protocol defines an interface for delegates of an [`AVCaptureVideoDataOutput`](avcapturevideodataoutput.md) object to receive captured video sample buffers and be notified of late sample buffers that were dropped.

The delegate of an [`AVCaptureVideoDataOutput`](avcapturevideodataoutput.md) object must adopt the `AVCaptureVideoDataOutputSampleBufferDelegate` protocol. The methods in this protocol are optional.

## Topics

### Managing sample buffer behavior

- [`captureOutput(_:didOutput:from:)`](avcapturevideodataoutputsamplebufferdelegate/captureoutput(__didoutput_from_)~0082f3.md) — Notifies the delegate that a new video frame was written.
- [`captureOutput(_:didDrop:from:)`](avcapturevideodataoutputsamplebufferdelegate/captureoutput(__diddrop_from_)~3fdfeb.md) — Notifies the delegate that a video frame was discarded.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving captured video data

- [`setSampleBufferDelegate(_:queue:)`](avcapturevideodataoutput/setsamplebufferdelegate(__queue_)~f356dc.md) — Sets the sample buffer delegate and the queue for invoking callbacks.
- [`sampleBufferDelegate`](avcapturevideodataoutput/samplebufferdelegate.md) — The capture object’s delegate.
- [`sampleBufferCallbackQueue`](avcapturevideodataoutput/samplebuffercallbackqueue.md) — The queue on which the system invokes delegate callbacks.
