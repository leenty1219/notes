---
title: "pauseRecording()"
path: /documentation/avfoundation/avcapturefileoutput/pauserecording()
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput/pauserecording()
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 10.7+, tvOS 18.0+"
---

# pauseRecording()

*Instance Method*

Pauses recording to the current output file.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 10.7+, tvOS 18.0+

```swift
func pauseRecording()
```

## Discussion

This method causes the receiver to stop writing captured samples to the current output file returned by [`outputFileURL`](outputfileurl.md), but leaves the file open so that samples can be written to it in the future, if [`resumeRecording()`](resumerecording().md) is called. This allows you to record multiple media segments that are not contiguous in time to a single file.

In macOS, if this method is called within the captureOutput:didOutputSampleBuffer:fromConnection: delegate method, the last samples written to the current file are guaranteed to be those that were output immediately before those in the sample buffer passed to that method.

## See Also

### Related Documentation

- [`isRecordingPaused`](isrecordingpaused.md) — Indicates whether recording to the current output file is paused.

### Managing recording

- [`startRecording(to:recordingDelegate:)`](startrecording(to_recordingdelegate_)~e60aeb.md) — Starts recording media to the specified output URL.
- [`stopRecording()`](stoprecording().md) — Tells the receiver to stop recording to the current file.
- [`resumeRecording()`](resumerecording().md) — Resumes recording to the current output file after it was previously paused using [`pauseRecording()`](pauserecording().md).
