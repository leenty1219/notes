---
title: "audioPlayerBeginInterruption(_:)"
path: /documentation/avfaudio/avaudioplayerdelegate/audioplayerbegininterruption(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayerdelegate/audioplayerbegininterruption(_:)
kind: method
module: AVFAudio
platforms: "iOS 2.2+ (deprecated 8.0), iPadOS 2.2+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioPlayerBeginInterruption(_:)

*Instance Method*

Tells the delegate when the system interrupts the audio player’s playback.

**Availability:** iOS 2.2+ (deprecated 8.0), iPadOS 2.2+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioPlayerBeginInterruption(_ player: AVAudioPlayer)
```

## Parameters

- `player`: The interrupted audio player.

## See Also

### Responding to audio interruptions

- [`audioPlayerEndInterruption(_:)`](audioplayerendinterruption(__)~c46844.md) — Tells the delegate when the audio session interruption ends. *(deprecated)*
- [`audioPlayerEndInterruption(_:withOptions:)`](audioplayerendinterruption(__withoptions_)~0dd93c.md) — Tells the delegate when the audio session interruption ends with options. *(deprecated)*
- [`audioPlayerEndInterruption(_:withFlags:)`](audioplayerendinterruption(__withflags_)~2ec7e4.md) — Tells the delegate when the audio session interruption ends with flags. *(deprecated)*
