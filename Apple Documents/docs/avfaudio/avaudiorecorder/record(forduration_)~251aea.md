---
title: "record(forDuration:)"
path: /documentation/avfaudio/avaudiorecorder/record(forduration:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/record(forduration:)
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# record(forDuration:)

*Instance Method*

Records audio for the indicated duration of time.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
func record(forDuration duration: TimeInterval) -> Bool
```

## Parameters

- `duration`: The duration of time to record, in seconds.

## Return Value

[`true`](../../swift/true.md) if successful; otherwise [`false`](../../swift/false.md).

## Discussion

The recorder stops recording when it reaches the indicated duration.

Calling this method implicitly calls [`prepareToRecord()`](preparetorecord().md), which creates an audio file and prepares the system for recording.

## See Also

### Controlling recording

- [`prepareToRecord()`](preparetorecord().md) — Creates an audio file and prepares the system for recording.
- [`record()`](record().md) — Starts or resumes audio recording.
- [`record(atTime:)`](record(attime_)~d5e621.md) — Records audio starting at a specific time.
- [`record(atTime:forDuration:)`](record(attime_forduration_)~5fc681.md) — Records audio starting at a specific time for the indicated duration.
- [`pause()`](pause().md) — Pauses an audio recording.
- [`stop()`](stop().md) — Stops recording and closes the audio file.
- [`isRecording`](isrecording.md) — A Boolean value that indicates whether the audio recorder is recording.
- [`deleteRecording()`](deleterecording().md) — Deletes a recorded audio file.
