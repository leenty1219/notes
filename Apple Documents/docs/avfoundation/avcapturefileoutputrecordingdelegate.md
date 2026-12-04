---
title: "AVCaptureFileOutputRecordingDelegate"
path: /documentation/avfoundation/avcapturefileoutputrecordingdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutputrecordingdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureFileOutputRecordingDelegate

*Protocol*

Methods for responding to events that occur while recording captured media to a file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
protocol AVCaptureFileOutputRecordingDelegate : NSObjectProtocol
```

## Overview

Defines an interface for delegates of [`AVCaptureFileOutput`](avcapturefileoutput.md) to respond to events that occur in the process of recording a single file.

The delegate of an `AVCaptureFileOutput` object must adopt the `AVCaptureFileOutputRecordingDelegate` protocol.

## Topics

### Delegate methods

- [`fileOutput(_:didStartRecordingTo:from:)`](avcapturefileoutputrecordingdelegate/fileoutput(__didstartrecordingto_from_)~b1a995.md) — Informs the delegate when the output has started writing to a file.
- [`fileOutput(_:didStartRecordingTo:startPTS:from:)`](avcapturefileoutputrecordingdelegate/fileoutput(__didstartrecordingto_startpts_from_)~901eb8.md)
- [`fileOutput(_:willFinishRecordingTo:from:error:)`](avcapturefileoutputrecordingdelegate/fileoutput(__willfinishrecordingto_from_error_)~2226d7.md) — Informs the delegate when the output will stop writing new samples to a file.
- [`fileOutput(_:didFinishRecordingTo:from:error:)`](avcapturefileoutputrecordingdelegate/fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) — Informs the delegate when all pending data has been written to an output file.
- [`fileOutput(_:didPauseRecordingTo:from:)`](avcapturefileoutputrecordingdelegate/fileoutput(__didpauserecordingto_from_)~a7117b.md) — Called whenever the output is recording to a file and successfully pauses the recording at the request of a client.
- [`fileOutput(_:didResumeRecordingTo:from:)`](avcapturefileoutputrecordingdelegate/fileoutput(__didresumerecordingto_from_)~d7dc99.md) — Called whenever the output, at the request of the client, successfully resumes a file recording that was paused.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### File capture

- [Recording movies in alternative formats](recording-movies-in-alternative-formats.md) — Change the default format for capturing movie files.
- [`AVCaptureMovieFileOutput`](avcapturemoviefileoutput.md) — A capture output that records video and audio to a QuickTime movie file.
- [`AVCaptureAudioFileOutput`](avcaptureaudiofileoutput.md) — A capture output that records audio and saves the recorded audio to a file.
- [`AVCaptureFileOutput`](avcapturefileoutput.md) — The abstract superclass for capture outputs that can record captured data to a file.
- [`AVCaptureFileOutputDelegate`](avcapturefileoutputdelegate.md) — Methods for monitoring or controlling the output of a media file capture.
