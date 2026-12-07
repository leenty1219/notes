---
title: "playAudio(at:)"
path: /documentation/avfaudio/avaudioplayernode/playaudio(at:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/playaudio(at:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# playAudio(at:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func playAudio(at when: AVAudioTime?) throws
```

## Parameters

- `when`: The node time at which to start or resume playback. nil signifies “now”.

## Discussion

Start or resume playback at a specific time.

This node is initially paused. Requests to play buffers or file segments are enqueued, and any necessary decoding begins immediately. Playback does not begin, however, until the player has started playing, via this method.

Note that providing an AVAudioTime which is past (before lastRenderTime) will cause the player to begin playback immediately.

E.g. To start a player X seconds in future:

## See Also

### Controlling playback

- [`prepare(withFrameCount:)`](prepare(withframecount_)~167f5f.md) — Prepares the file regions or buffers you schedule for playback.
- [`playAudio()`](playaudio().md)
- [`play()`](play().md) — Starts or resumes playback immediately. *(deprecated)*
- [`play(at:)`](play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is playing.
- [`pause()`](pause().md) — Pauses the node’s playback.
- [`stop()`](stop().md) — Clears all of the node’s events you schedule and stops playback.
