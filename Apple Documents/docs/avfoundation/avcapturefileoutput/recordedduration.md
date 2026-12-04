---
title: "recordedDuration"
path: /documentation/avfoundation/avcapturefileoutput/recordedduration
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput/recordedduration
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# recordedDuration

*Instance Property*

Indicates the duration of the media recorded to the current output file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var recordedDuration: CMTime { get }
```

## Discussion

If recording is in progress, this property returns the total time recorded so far.

## See Also

### Setting file output properties

- [`delegate`](delegate.md) — The delegate object for the capture file output.
- [`maxRecordedDuration`](maxrecordedduration.md) — The longest duration allowed for the recording.
- [`maxRecordedFileSize`](maxrecordedfilesize.md) — The maximum size, in bytes, of the data that should be recorded by the receiver.
- [`minFreeDiskSpaceLimit`](minfreediskspacelimit.md) — The minimum amount of free space, in bytes, required for recording to continue on a given volume.
- [`outputFileURL`](outputfileurl.md) — The URL to which output is directed.
- [`recordedFileSize`](recordedfilesize.md) — Indicates the size, in bytes, of the data recorded to the current output file.
- [`isRecording`](isrecording.md) — Indicates whether recording is in progress.
- [`isRecordingPaused`](isrecordingpaused.md) — Indicates whether recording to the current output file is paused.
