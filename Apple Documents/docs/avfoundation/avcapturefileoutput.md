---
title: "AVCaptureFileOutput"
path: /documentation/avfoundation/avcapturefileoutput
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureFileOutput

*Class*

The abstract superclass for capture outputs that can record captured data to a file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
class AVCaptureFileOutput
```

## Topics

### Setting file output properties

- [`delegate`](avcapturefileoutput/delegate.md) — The delegate object for the capture file output.
- [`maxRecordedDuration`](avcapturefileoutput/maxrecordedduration.md) — The longest duration allowed for the recording.
- [`maxRecordedFileSize`](avcapturefileoutput/maxrecordedfilesize.md) — The maximum size, in bytes, of the data that should be recorded by the receiver.
- [`minFreeDiskSpaceLimit`](avcapturefileoutput/minfreediskspacelimit.md) — The minimum amount of free space, in bytes, required for recording to continue on a given volume.
- [`outputFileURL`](avcapturefileoutput/outputfileurl.md) — The URL to which output is directed.
- [`recordedDuration`](avcapturefileoutput/recordedduration.md) — Indicates the duration of the media recorded to the current output file.
- [`recordedFileSize`](avcapturefileoutput/recordedfilesize.md) — Indicates the size, in bytes, of the data recorded to the current output file.
- [`isRecording`](avcapturefileoutput/isrecording.md) — Indicates whether recording is in progress.
- [`isRecordingPaused`](avcapturefileoutput/isrecordingpaused.md) — Indicates whether recording to the current output file is paused.

### Managing recording

- [`startRecording(to:recordingDelegate:)`](avcapturefileoutput/startrecording(to_recordingdelegate_)~e60aeb.md) — Starts recording media to the specified output URL.
- [`stopRecording()`](avcapturefileoutput/stoprecording().md) — Tells the receiver to stop recording to the current file.
- [`pauseRecording()`](avcapturefileoutput/pauserecording().md) — Pauses recording to the current output file.
- [`resumeRecording()`](avcapturefileoutput/resumerecording().md) — Resumes recording to the current output file after it was previously paused using [`pauseRecording()`](avcapturefileoutput/pauserecording().md).

## Relationships

### Inherits From

- [`AVCaptureOutput`](avcaptureoutput.md) — An abstract superclass for objects that provide media output destinations for a capture session.

### Inherited By

- [`AVCaptureAudioFileOutput`](avcaptureaudiofileoutput.md) — A capture output that records audio and saves the recorded audio to a file.
- [`AVCaptureMovieFileOutput`](avcapturemoviefileoutput.md) — A capture output that records video and audio to a QuickTime movie file.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### File capture

- [Recording movies in alternative formats](recording-movies-in-alternative-formats.md) — Change the default format for capturing movie files.
- [`AVCaptureMovieFileOutput`](avcapturemoviefileoutput.md) — A capture output that records video and audio to a QuickTime movie file.
- [`AVCaptureAudioFileOutput`](avcaptureaudiofileoutput.md) — A capture output that records audio and saves the recorded audio to a file.
- [`AVCaptureFileOutputDelegate`](avcapturefileoutputdelegate.md) — Methods for monitoring or controlling the output of a media file capture.
- [`AVCaptureFileOutputRecordingDelegate`](avcapturefileoutputrecordingdelegate.md) — Methods for responding to events that occur while recording captured media to a file.
