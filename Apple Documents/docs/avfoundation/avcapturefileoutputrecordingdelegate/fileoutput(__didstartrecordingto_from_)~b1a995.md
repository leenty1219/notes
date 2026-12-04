---
title: "fileOutput(_:didStartRecordingTo:from:)"
path: /documentation/avfoundation/avcapturefileoutputrecordingdelegate/fileoutput(_:didstartrecordingto:from:)
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutputrecordingdelegate/fileoutput(_:didstartrecordingto:from:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# fileOutput(_:didStartRecordingTo:from:)

*Instance Method*

Informs the delegate when the output has started writing to a file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
optional func fileOutput(_ output: AVCaptureFileOutput, didStartRecordingTo fileURL: URL, from connections: [AVCaptureConnection])
```

## Parameters

- `output`: The capture file output that started writing the file.
- `fileURL`: The file URL of the file that is being written.
- `connections`: An array of [`AVCaptureConnection`](../avcaptureconnection.md) objects attached to the file output that provided the data that is being written to the file.

## Discussion

If an error condition prevents any data from being written, this method may not be called. [`fileOutput(_:willFinishRecordingTo:from:error:)`](fileoutput(__willfinishrecordingto_from_error_)~2226d7.md) and [`fileOutput(_:didFinishRecordingTo:from:error:)`](fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) are always called, even if no data is written.

You should not assume that this method will be called on a specific thread, and should make this method as efficient as possible.

## See Also

### Delegate methods

- [`fileOutput(_:didStartRecordingTo:startPTS:from:)`](fileoutput(__didstartrecordingto_startpts_from_)~901eb8.md)
- [`fileOutput(_:willFinishRecordingTo:from:error:)`](fileoutput(__willfinishrecordingto_from_error_)~2226d7.md) — Informs the delegate when the output will stop writing new samples to a file.
- [`fileOutput(_:didFinishRecordingTo:from:error:)`](fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) — Informs the delegate when all pending data has been written to an output file.
- [`fileOutput(_:didPauseRecordingTo:from:)`](fileoutput(__didpauserecordingto_from_)~a7117b.md) — Called whenever the output is recording to a file and successfully pauses the recording at the request of a client.
- [`fileOutput(_:didResumeRecordingTo:from:)`](fileoutput(__didresumerecordingto_from_)~d7dc99.md) — Called whenever the output, at the request of the client, successfully resumes a file recording that was paused.
