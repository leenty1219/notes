---
title: "fileOutput(_:didResumeRecordingTo:from:)"
path: /documentation/avfoundation/avcapturefileoutputrecordingdelegate/fileoutput(_:didresumerecordingto:from:)
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutputrecordingdelegate/fileoutput(_:didresumerecordingto:from:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 10.7+, tvOS 18.0+"
---

# fileOutput(_:didResumeRecordingTo:from:)

*Instance Method*

Called whenever the output, at the request of the client, successfully resumes a file recording that was paused.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 10.7+, tvOS 18.0+

```swift
optional func fileOutput(_ output: AVCaptureFileOutput, didResumeRecordingTo fileURL: URL, from connections: [AVCaptureConnection])
```

## Parameters

- `output`: The capture file output that has resumed its paused file recording.
- `fileURL`: The file URL of the file that is being written.
- `connections`: An array of [`AVCaptureConnection`](../avcaptureconnection.md) objects attached to the file output that provided the data that is being written to the file.

## Discussion

Delegates can use this method to be informed when a request to resume recording is actually respected.

It is safe for delegates to change what the file output is currently doing (starting a new file, for example) from within this method. If recording to a file is stopped, either manually or due to an error, this method is not guaranteed to be called, even if a previous call to [`resumeRecording()`](../avcapturefileoutput/resumerecording().md) was made.

You should not assume that this method will be called on a specific thread, and should make this method as efficient as possible.

## See Also

### Delegate methods

- [`fileOutput(_:didStartRecordingTo:from:)`](fileoutput(__didstartrecordingto_from_)~b1a995.md) — Informs the delegate when the output has started writing to a file.
- [`fileOutput(_:didStartRecordingTo:startPTS:from:)`](fileoutput(__didstartrecordingto_startpts_from_)~901eb8.md)
- [`fileOutput(_:willFinishRecordingTo:from:error:)`](fileoutput(__willfinishrecordingto_from_error_)~2226d7.md) — Informs the delegate when the output will stop writing new samples to a file.
- [`fileOutput(_:didFinishRecordingTo:from:error:)`](fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) — Informs the delegate when all pending data has been written to an output file.
- [`fileOutput(_:didPauseRecordingTo:from:)`](fileoutput(__didpauserecordingto_from_)~a7117b.md) — Called whenever the output is recording to a file and successfully pauses the recording at the request of a client.
