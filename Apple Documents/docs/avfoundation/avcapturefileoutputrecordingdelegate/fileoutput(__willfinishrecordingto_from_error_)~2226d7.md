---
title: "fileOutput(_:willFinishRecordingTo:from:error:)"
path: /documentation/avfoundation/avcapturefileoutputrecordingdelegate/fileoutput(_:willfinishrecordingto:from:error:)
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutputrecordingdelegate/fileoutput(_:willfinishrecordingto:from:error:)
kind: method
module: AVFoundation
platforms: "macOS 10.7+"
---

# fileOutput(_:willFinishRecordingTo:from:error:)

*Instance Method*

Informs the delegate when the output will stop writing new samples to a file.

**Availability:** macOS 10.7+

```swift
optional func fileOutput(_ output: AVCaptureFileOutput, willFinishRecordingTo fileURL: URL, from connections: [AVCaptureConnection], error: (any Error)?)
```

## Parameters

- `output`: The capture file output that will finish writing the file.
- `fileURL`: The file URL of the file that is being written.
- `connections`: An array of [`AVCaptureConnection`](../avcaptureconnection.md) objects attached to the file output that provided the data that is being written to the file.
- `error`: An error describing what caused the file to stop recording, or `nil` if there was no error.

## Discussion

This method is called when the file output will stop recording new samples to the file at [`outputFileURL`](../avcapturefileoutput/outputfileurl.md), either because [`startRecording(to:recordingDelegate:)`](../avcapturefileoutput/startrecording(to_recordingdelegate_)~e60aeb.md) or [`stopRecording()`](../avcapturefileoutput/stoprecording().md) was called, or because an error (described by the error parameter) occurred (if no error occurred, the error parameter is `nil`).

This method is always called for each recording request, even if no data is successfully written to the file.

You should not assume that this method will be called on a specific thread, and should make this method as efficient as possible.

## See Also

### Delegate methods

- [`fileOutput(_:didStartRecordingTo:from:)`](fileoutput(__didstartrecordingto_from_)~b1a995.md) — Informs the delegate when the output has started writing to a file.
- [`fileOutput(_:didStartRecordingTo:startPTS:from:)`](fileoutput(__didstartrecordingto_startpts_from_)~901eb8.md)
- [`fileOutput(_:didFinishRecordingTo:from:error:)`](fileoutput(__didfinishrecordingto_from_error_)~65c0da.md) — Informs the delegate when all pending data has been written to an output file.
- [`fileOutput(_:didPauseRecordingTo:from:)`](fileoutput(__didpauserecordingto_from_)~a7117b.md) — Called whenever the output is recording to a file and successfully pauses the recording at the request of a client.
- [`fileOutput(_:didResumeRecordingTo:from:)`](fileoutput(__didresumerecordingto_from_)~d7dc99.md) — Called whenever the output, at the request of the client, successfully resumes a file recording that was paused.
