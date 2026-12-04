---
title: "prepareToPlay()"
path: /documentation/avfaudio/avmidiplayer/preparetoplay()
url: https://developer.apple.com/documentation/avfaudio/avmidiplayer/preparetoplay()
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# prepareToPlay()

*Instance Method*

Prepares the player to play the sequence by prerolling all events.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func prepareToPlay()
```

## Discussion

The system automatically calls this method on playback, but calling it in advance minimizes the delay between calling [`play(_:)`](play(__)~cda039.md) and the start of sound output.

## See Also

### Controlling playback

- [`play(_:)`](play(__)~cda039.md) — Plays the MIDI sequence.
- [`AVMIDIPlayerCompletionHandler`](../avmidiplayercompletionhandler.md) — A callback the system invokes when MIDI playback completes.
- [`stop()`](stop().md) — Stops playing the sequence.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the sequence is playing.
