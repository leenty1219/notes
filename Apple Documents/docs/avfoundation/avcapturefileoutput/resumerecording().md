---
title: "resumeRecording()"
path: /documentation/avfoundation/avcapturefileoutput/resumerecording()
url: https://developer.apple.com/documentation/avfoundation/avcapturefileoutput/resumerecording()
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 10.7+, tvOS 18.0+"
---

# resumeRecording()

*Instance Method*

Resumes recording to the current output file after it was previously paused using [`pauseRecording()`](pauserecording().md).

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 10.7+, tvOS 18.0+

```swift
func resumeRecording()
```

## Discussion

This method causes the receiver to resume writing captured samples to the current output file returned by [`outputFileURL`](outputfileurl.md), after recording was previously paused using [`pauseRecording()`](pauserecording().md). This allows you to record multiple media segments that are not contiguous in time to a single file.

In macOS, if this method is called within the captureOutput:didOutputSampleBuffer:fromConnection: delegate method, the first samples written to the current file are guaranteed to be those contained in the sample buffer passed to        that method.

## See Also

### Related Documentation

- [`isRecordingPaused`](isrecordingpaused.md) — Indicates whether recording to the current output file is paused.

### Managing recording

- [`startRecording(to:recordingDelegate:)`](startrecording(to_recordingdelegate_)~e60aeb.md) — Starts recording media to the specified output URL.
- [`stopRecording()`](stoprecording().md) — Tells the receiver to stop recording to the current file.
- [`pauseRecording()`](pauserecording().md) — Pauses recording to the current output file.
