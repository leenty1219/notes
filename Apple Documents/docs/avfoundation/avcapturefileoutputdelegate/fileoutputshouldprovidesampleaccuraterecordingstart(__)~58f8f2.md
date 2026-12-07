---
title: "fileOutputShouldProvideSampleAccurateRecordingStart(_:)"
path: /documentation/avfoundation/avcapturefileoutputdelegate/fileoutputshouldprovidesampleaccuraterecordingstart(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutputdelegate/fileoutputshouldprovidesampleaccuraterecordingstart(_:)
kind: method
module: AVFoundation
platforms: "macOS 10.8+"
---

# fileOutputShouldProvideSampleAccurateRecordingStart(_:)

*Instance Method*

Allows a client to opt in to frame accurate recording in [`fileOutput(_:didOutputSampleBuffer:from:)`](fileoutput(__didoutputsamplebuffer_from_)~1ae797.md).

**Availability:** macOS 10.8+

```swift
func fileOutputShouldProvideSampleAccurateRecordingStart(_ output: AVCaptureFileOutput) -> Bool
```

## Parameters

- `output`: The capture file output instance that is associated with the delegate.

## Return Value

[`true`](../../swift/true.md) if frame accurate recording is required; otherwise [`false`](../../swift/false.md).

## Discussion

In apps linked before OS X Mountain Lion, delegates that implement the [`fileOutput(_:didOutputSampleBuffer:from:)`](fileoutput(__didoutputsamplebuffer_from_)~1ae797.md) method can ensure that starting and stopping a recording is frame accurate by calling [`startRecording(to:recordingDelegate:)`](../avcapturefileoutput/startrecording(to_recordingdelegate_)~e60aeb.md) or [`stopRecording()`](../avcapturefileoutput/stoprecording().md) from within the callback. Frame accurate recording requires the capture output to apply outputSettings when the session starts running, so it is ready to start and/or stop recording on any given frame boundary. Applying compression settings for the entire length of the session has power, thermal, and CPU implications.

In apps linked on or after OS X Mountain Lion, delegates must implement this method to indicate whether frame accurate recording is required. The capture file output calls this method only once when the delegate is added and never again. If your delegate returns [`false`](../../swift/false.md), the capture file output applies compression settings only when [`startRecording(to:recordingDelegate:)`](../avcapturefileoutput/startrecording(to_recordingdelegate_)~e60aeb.md) is called and disables these settings once the recording stops.

## See Also

### Sample processing

- [`fileOutput(_:didOutputSampleBuffer:from:)`](fileoutput(__didoutputsamplebuffer_from_)~1ae797.md) — Gives the delegate the opportunity to inspect samples as they are received by the output and start and stop recording at exact times.
