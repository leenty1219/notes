---
title: "stop()"
path: /documentation/avfaudio/avaudiosequencer/stop()
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/stop()
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# stop()

*Instance Method*

Stops the sequencer’s player.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func stop()
```

## Discussion

Stopping the player leaves it in an unprerolled state, but stores the playback position so that a subsequent call to [`start()`](start().md) resumes where it stops. This action doesn’t stop an audio engine you associate with it.

## See Also

### Operating an audio sequencer

- [`prepareToPlay()`](preparetoplay().md) — Gets ready to play the sequence by prerolling all events.
- [`start()`](start().md) — Starts the sequencer’s player.
