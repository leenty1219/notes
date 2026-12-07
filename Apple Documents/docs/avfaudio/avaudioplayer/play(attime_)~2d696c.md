---
title: "play(atTime:)"
path: /documentation/avfaudio/avaudioplayer/play(attime:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/play(attime:)
kind: method
module: AVFAudio
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# play(atTime:)

*Instance Method*

Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func play(atTime time: TimeInterval) -> Bool
```

## Parameters

- `time`: The audio device time to begin playback. This time must be later than the device’s current time.

## Return Value

[`true`](../../swift/true.md) if playback starts successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

Use this method to precisely synchronize the playback of two or more audio player objects as the following example shows:

```swift
func startSynchronizedPlayback() {
    // Create a time offset relative to the current device time.
    let timeOffset = playerOne.deviceCurrentTime + 0.01
    
    // Start playback of both players at the same time.
    playerOne.play(atTime: timeOffset)
    playerTwo.play(atTime: timeOffset)
}
```

Calling this method implicitly calls [`prepareToPlay()`](preparetoplay().md) if the audio player is unprepared for playback.

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player for audio playback.
- [`play()`](play().md) — Plays audio asynchronously.
- [`pause()`](pause().md) — Pauses audio playback.
- [`stop()`](stop().md) — Stops playback and undoes the setup the system requires for playback.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is currently playing audio.
