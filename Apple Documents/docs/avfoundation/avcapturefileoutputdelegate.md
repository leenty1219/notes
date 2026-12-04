---
title: "AVCaptureFileOutputDelegate"
path: /documentation/avfoundation/avcapturefileoutputdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutputdelegate
kind: protocol
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVCaptureFileOutputDelegate

*Protocol*

Methods for monitoring or controlling the output of a media file capture.

**Availability:** macOS 10.7+

```swift
protocol AVCaptureFileOutputDelegate : NSObjectProtocol
```

## Overview

The `AVCaptureFileOutputDelegate` protocol defines an interface for delegates of an [`AVCaptureFileOutput`](avcapturefileoutput.md) object to monitor and control recordings along exact sample boundaries.

## Topics

### Sample processing

- [`fileOutputShouldProvideSampleAccurateRecordingStart(_:)`](avcapturefileoutputdelegate/fileoutputshouldprovidesampleaccuraterecordingstart(__)~58f8f2.md) — Allows a client to opt in to frame accurate recording in [`fileOutput(_:didOutputSampleBuffer:from:)`](avcapturefileoutputdelegate/fileoutput(__didoutputsamplebuffer_from_)~1ae797.md).
- [`fileOutput(_:didOutputSampleBuffer:from:)`](avcapturefileoutputdelegate/fileoutput(__didoutputsamplebuffer_from_)~1ae797.md) — Gives the delegate the opportunity to inspect samples as they are received by the output and start and stop recording at exact times.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### File capture

- [Recording movies in alternative formats](recording-movies-in-alternative-formats.md) — Change the default format for capturing movie files.
- [`AVCaptureMovieFileOutput`](avcapturemoviefileoutput.md) — A capture output that records video and audio to a QuickTime movie file.
- [`AVCaptureAudioFileOutput`](avcaptureaudiofileoutput.md) — A capture output that records audio and saves the recorded audio to a file.
- [`AVCaptureFileOutput`](avcapturefileoutput.md) — The abstract superclass for capture outputs that can record captured data to a file.
- [`AVCaptureFileOutputRecordingDelegate`](avcapturefileoutputrecordingdelegate.md) — Methods for responding to events that occur while recording captured media to a file.
