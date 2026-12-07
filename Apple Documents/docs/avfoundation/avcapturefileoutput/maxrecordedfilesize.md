---
title: "maxRecordedFileSize"
path: /documentation/avfoundation/avcapturefileoutput/maxrecordedfilesize
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput/maxrecordedfilesize
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# maxRecordedFileSize

*Instance Property*

The maximum size, in bytes, of the data that should be recorded by the receiver.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var maxRecordedFileSize: Int64 { get set }
```

## Discussion

This property specifies a hard limit on the data size of recorded files. Recording is stopped when the limit is reached and the [`fileOutput(_:didFinishRecordingTo:from:error:)`](../avcapturefileoutputrecordingdelegate/fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) delegate method is invoked with an appropriate error. The default value of this property is `0`, which indicates no limit.

## See Also

### Setting file output properties

- [`delegate`](delegate.md) — The delegate object for the capture file output.
- [`maxRecordedDuration`](maxrecordedduration.md) — The longest duration allowed for the recording.
- [`minFreeDiskSpaceLimit`](minfreediskspacelimit.md) — The minimum amount of free space, in bytes, required for recording to continue on a given volume.
- [`outputFileURL`](outputfileurl.md) — The URL to which output is directed.
- [`recordedDuration`](recordedduration.md) — Indicates the duration of the media recorded to the current output file.
- [`recordedFileSize`](recordedfilesize.md) — Indicates the size, in bytes, of the data recorded to the current output file.
- [`isRecording`](isrecording.md) — Indicates whether recording is in progress.
- [`isRecordingPaused`](isrecordingpaused.md) — Indicates whether recording to the current output file is paused.
