---
title: "AVCaptureAudioFileOutput"
path: /documentation/avfoundation/avcaptureaudiofileoutput
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiofileoutput
kind: class
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVCaptureAudioFileOutput

*Class*

A capture output that records audio and saves the recorded audio to a file.

**Availability:** macOS 10.7+

```swift
class AVCaptureAudioFileOutput
```

## Overview

`AVCaptureAudioFileOutput` implements the complete file recording interface declared by [`AVCaptureFileOutput`](avcapturefileoutput.md) for writing media data to audio files. In addition, you can configure options specific to the audio file formats, including writing metadata collections to each file and specifying audio encoding options. `AVCaptureAudioFileOutput` does not, however, support [`startRecording(to:recordingDelegate:)`](avcapturefileoutput/startrecording(to_recordingdelegate_)~e60aeb.md)—use [`startRecording(to:outputFileType:recordingDelegate:)`](avcaptureaudiofileoutput/startrecording(to_outputfiletype_recordingdelegate_)~04fd4f.md) instead.

## Topics

### Discovering supported types

- [`availableOutputFileTypes()`](avcaptureaudiofileoutput/availableoutputfiletypes().md) — Returns an array containing UTIs identifying the file types `AVCaptureAudioFileOutput` can write.

### Starting a recording

- [`startRecording(to:outputFileType:recordingDelegate:)`](avcaptureaudiofileoutput/startrecording(to_outputfiletype_recordingdelegate_)~04fd4f.md) — Tells the receiver to start recording to a new file of the specified format, and specifies a delegate that will be notified when recording is finished.

### Configuring output

- [`audioSettings`](avcaptureaudiofileoutput/audiosettings.md) — The settings used to decode or re-encode audio before it is output by the receiver.
- [`metadata`](avcaptureaudiofileoutput/metadata.md) — A collection of metadata to be written to the receiver’s output files.

### Creating output

- [`init()`](avcaptureaudiofileoutput/init().md) — Creates a new audio file output.

## Relationships

### Inherits From

- [`AVCaptureFileOutput`](avcapturefileoutput.md) — The abstract superclass for capture outputs that can record captured data to a file.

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
- [`AVCaptureFileOutput`](avcapturefileoutput.md) — The abstract superclass for capture outputs that can record captured data to a file.
- [`AVCaptureFileOutputDelegate`](avcapturefileoutputdelegate.md) — Methods for monitoring or controlling the output of a media file capture.
- [`AVCaptureFileOutputRecordingDelegate`](avcapturefileoutputrecordingdelegate.md) — Methods for responding to events that occur while recording captured media to a file.
