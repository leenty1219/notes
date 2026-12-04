---
title: "AVCaptureViewDelegate"
path: /documentation/avkit/avcaptureviewdelegate
url: https://developer.apple.com/documentation/avkit/avcaptureviewdelegate
kind: protocol
module: AVKit
platforms: "macOS 10.9+"
---

# AVCaptureViewDelegate

*Protocol*

The protocol that defines the methods you can implement to respond to capture view events.

**Availability:** macOS 10.9+

```swift
protocol AVCaptureViewDelegate : NSObjectProtocol
```

## Topics

### Starting a new recording

- [`captureView(_:startRecordingTo:)`](avcaptureviewdelegate/captureview(__startrecordingto_)~1ffcd0.md) — Tells the delegate that the user has made a request to start a new recording.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Capture views

- [`AVCaptureView`](avcaptureview.md) — A view that displays standard user interface controls for capturing media data.
