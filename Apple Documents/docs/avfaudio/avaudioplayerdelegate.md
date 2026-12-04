---
title: "AVAudioPlayerDelegate"
path: /documentation/avfaudio/avaudioplayerdelegate
url: https://developer.apple.com/documentation/avfaudio/avaudioplayerdelegate
kind: protocol
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioPlayerDelegate

*Protocol*

A protocol that defines the methods to respond to audio playback events and decoding errors.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@MainActor protocol AVAudioPlayerDelegate : NSObjectProtocol
```

## Overview

All of the methods in this protocol are optional.

## Topics

### Responding to playback completion

- [`audioPlayerDidFinishPlaying(_:successfully:)`](avaudioplayerdelegate/audioplayerdidfinishplaying(__successfully_)~61ef09.md) — Tells the delegate when the audio finishes playing.

### Responding to audio decoding errors

- [`audioPlayerDecodeErrorDidOccur(_:error:)`](avaudioplayerdelegate/audioplayerdecodeerrordidoccur(__error_)~0207c6.md) — Tells the delegate when an audio player encounters a decoding error during playback.

### Responding to audio interruptions

- [`audioPlayerBeginInterruption(_:)`](avaudioplayerdelegate/audioplayerbegininterruption(__)~77c3b0.md) — Tells the delegate when the system interrupts the audio player’s playback. *(deprecated)*
- [`audioPlayerEndInterruption(_:)`](avaudioplayerdelegate/audioplayerendinterruption(__)~c46844.md) — Tells the delegate when the audio session interruption ends. *(deprecated)*
- [`audioPlayerEndInterruption(_:withOptions:)`](avaudioplayerdelegate/audioplayerendinterruption(__withoptions_)~0dd93c.md) — Tells the delegate when the audio session interruption ends with options. *(deprecated)*
- [`audioPlayerEndInterruption(_:withFlags:)`](avaudioplayerdelegate/audioplayerendinterruption(__withflags_)~2ec7e4.md) — Tells the delegate when the audio session interruption ends with flags. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Responding to player events

- [`delegate`](avaudioplayer/delegate.md) — The delegate object for the audio player.
