---
title: "captureView(_:startRecordingTo:)"
path: /documentation/avkit/avcaptureviewdelegate/captureview(_:startrecordingto:)
url: https://developer.apple.com/documentation/avkit/avcaptureviewdelegate/captureview(_:startrecordingto:)
kind: method
module: AVKit
platforms: "macOS 10.10+"
---

# captureView(_:startRecordingTo:)

*Instance Method*

Tells the delegate that the user has made a request to start a new recording.

**Availability:** macOS 10.10+

```swift
func captureView(_ captureView: AVCaptureView, startRecordingTo fileOutput: AVCaptureFileOutput)
```

## Parameters

- `captureView`: The capture view.
- `fileOutput`: The capture file output.

## Discussion

If the capture file output is an instance of [`AVCaptureMovieFileOutput`](../../avfoundation/avcapturemoviefileoutput.md), you start recording by calling [`startRecording(to:recordingDelegate:)`](../../avfoundation/avcapturefileoutput/startrecording(to_recordingdelegate_)~e60aeb.md) on the capture file output.
