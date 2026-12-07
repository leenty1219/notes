---
title: "isPlaying"
path: /documentation/avfaudio/avmidiplayer/isplaying
url: https://developer.apple.com/documentation/avfaudio/avmidiplayer/isplaying
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# isPlaying

*Instance Property*

A Boolean value that indicates whether the sequence is playing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var isPlaying: Bool { get }
```

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player to play the sequence by prerolling all events.
- [`play(_:)`](play(__)~cda039.md) — Plays the MIDI sequence.
- [`AVMIDIPlayerCompletionHandler`](../avmidiplayercompletionhandler.md) — A callback the system invokes when MIDI playback completes.
- [`stop()`](stop().md) — Stops playing the sequence.
