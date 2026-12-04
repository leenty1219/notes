---
title: "record(atTime:)"
path: /documentation/avfaudio/avaudiorecorder/record(attime:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/record(attime:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# record(atTime:)

*Instance Method*

Records audio starting at a specific time.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
func record(atTime time: TimeInterval) -> Bool
```

## Parameters

- `time`: The time at which to start recording, relative to [`deviceCurrentTime`](devicecurrenttime.md).

## Return Value

[`true`](../../swift/true.md) if recording starts successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

You can call this method on a single recorder, or use it to synchronize the recording of multiple players as shown below.

```swift
func startSynchronizedRecording() {
    // Create a time offset relative to the current device time.
    let timeOffset = recorderOne.deviceCurrentTime + 0.01
    
    // Synchronize the recording time of both recorders.
    recorderOne.record(atTime: timeOffset)
    recorderTwo.record(atTime: timeOffset)
}
```

Calling this method implicitly calls [`prepareToRecord()`](preparetorecord().md), which creates an audio file and prepares the system for recording.

## See Also

### Controlling recording

- [`prepareToRecord()`](preparetorecord().md) — Creates an audio file and prepares the system for recording.
- [`record()`](record().md) — Starts or resumes audio recording.
- [`record(forDuration:)`](record(forduration_)~251aea.md) — Records audio for the indicated duration of time.
- [`record(atTime:forDuration:)`](record(attime_forduration_)~5fc681.md) — Records audio starting at a specific time for the indicated duration.
- [`pause()`](pause().md) — Pauses an audio recording.
- [`stop()`](stop().md) — Stops recording and closes the audio file.
- [`isRecording`](isrecording.md) — A Boolean value that indicates whether the audio recorder is recording.
- [`deleteRecording()`](deleterecording().md) — Deletes a recorded audio file.
