---
title: "recordedFileSize"
path: /documentation/avfoundation/avcapturefileoutput/recordedfilesize
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput/recordedfilesize
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# recordedFileSize

*Instance Property*

Indicates the size, in bytes, of the data recorded to the current output file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var recordedFileSize: Int64 { get }
```

## Discussion

If a recording is in progress, this property returns the size in bytes of the data recorded so far.

## See Also

### Setting file output properties

- [`delegate`](delegate.md) — The delegate object for the capture file output.
- [`maxRecordedDuration`](maxrecordedduration.md) — The longest duration allowed for the recording.
- [`maxRecordedFileSize`](maxrecordedfilesize.md) — The maximum size, in bytes, of the data that should be recorded by the receiver.
- [`minFreeDiskSpaceLimit`](minfreediskspacelimit.md) — The minimum amount of free space, in bytes, required for recording to continue on a given volume.
- [`outputFileURL`](outputfileurl.md) — The URL to which output is directed.
- [`recordedDuration`](recordedduration.md) — Indicates the duration of the media recorded to the current output file.
- [`isRecording`](isrecording.md) — Indicates whether recording is in progress.
- [`isRecordingPaused`](isrecordingpaused.md) — Indicates whether recording to the current output file is paused.
