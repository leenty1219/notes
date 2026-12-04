---
title: "minFreeDiskSpaceLimit"
path: /documentation/avfoundation/avcapturefileoutput/minfreediskspacelimit
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput/minfreediskspacelimit
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# minFreeDiskSpaceLimit

*Instance Property*

The minimum amount of free space, in bytes, required for recording to continue on a given volume.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var minFreeDiskSpaceLimit: Int64 { get set }
```

## Discussion

This property specifies a hard lower limit on the amount of free space that must remain on a target volume for recording to continue. Recording is stopped when the limit is reached and the [`fileOutput(_:didFinishRecordingTo:from:error:)`](../avcapturefileoutputrecordingdelegate/fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) delegate method is invoked with an appropriate error.

## See Also

### Setting file output properties

- [`delegate`](delegate.md) — The delegate object for the capture file output.
- [`maxRecordedDuration`](maxrecordedduration.md) — The longest duration allowed for the recording.
- [`maxRecordedFileSize`](maxrecordedfilesize.md) — The maximum size, in bytes, of the data that should be recorded by the receiver.
- [`outputFileURL`](outputfileurl.md) — The URL to which output is directed.
- [`recordedDuration`](recordedduration.md) — Indicates the duration of the media recorded to the current output file.
- [`recordedFileSize`](recordedfilesize.md) — Indicates the size, in bytes, of the data recorded to the current output file.
- [`isRecording`](isrecording.md) — Indicates whether recording is in progress.
- [`isRecordingPaused`](isrecordingpaused.md) — Indicates whether recording to the current output file is paused.
