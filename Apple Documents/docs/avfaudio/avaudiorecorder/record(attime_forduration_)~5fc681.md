---
title: "record(atTime:forDuration:)"
path: /documentation/avfaudio/avaudiorecorder/record(attime:forduration:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/record(attime:forduration:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# record(atTime:forDuration:)

*Instance Method*

Records audio starting at a specific time for the indicated duration.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
func record(atTime time: TimeInterval, forDuration duration: TimeInterval) -> Bool
```

## Parameters

- `time`: The time at which to start recording, relative to [`deviceCurrentTime`](devicecurrenttime.md).
- `duration`: The duration of time to record, in seconds.

## Return Value

[`true`](../../swift/true.md) if recording was successful; otherwise, [`false`](../../swift/false.md).

## Discussion

The recorder automatically stops recording when it reaches the indicated duration. You may also use it to synchronize recording of multiple recorders as shown below.

```swift
func startSynchronizedRecording() {
    // Create a start time relative to the current device time.
    let time = recorderOne.deviceCurrentTime + 0.01
    let duration: TimeInterval = 10.0
    
    // Synchronize recording of both recorders.
    recorderOne.record(atTime: time, forDuration: duration)
    recorderTwo.record(atTime: time, forDuration: duration)
}
```

Calling this method implicitly calls [`prepareToRecord()`](preparetorecord().md), which creates an audio file and prepares the system for recording.

## See Also

### Controlling recording

- [`prepareToRecord()`](preparetorecord().md) — Creates an audio file and prepares the system for recording.
- [`record()`](record().md) — Starts or resumes audio recording.
- [`record(atTime:)`](record(attime_)~d5e621.md) — Records audio starting at a specific time.
- [`record(forDuration:)`](record(forduration_)~251aea.md) — Records audio for the indicated duration of time.
- [`pause()`](pause().md) — Pauses an audio recording.
- [`stop()`](stop().md) — Stops recording and closes the audio file.
- [`isRecording`](isrecording.md) — A Boolean value that indicates whether the audio recorder is recording.
- [`deleteRecording()`](deleterecording().md) — Deletes a recorded audio file.
