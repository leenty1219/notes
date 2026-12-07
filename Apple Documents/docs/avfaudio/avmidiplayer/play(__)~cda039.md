---
title: "play(_:)"
path: /documentation/avfaudio/avmidiplayer/play(_:)
url: https://developer.apple.com/documentation/avfaudio/avmidiplayer/play(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# play(_:)

*Instance Method*

Plays the MIDI sequence.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func play(_ completionHandler: (@Sendable () -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func play() async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `completionHandler`: A closure the system calls when playback completes.

## Topics

### Completion handler

- [`AVMIDIPlayerCompletionHandler`](../avmidiplayercompletionhandler.md) — A callback the system invokes when MIDI playback completes.

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player to play the sequence by prerolling all events.
- [`AVMIDIPlayerCompletionHandler`](../avmidiplayercompletionhandler.md) — A callback the system invokes when MIDI playback completes.
- [`stop()`](stop().md) — Stops playing the sequence.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the sequence is playing.
