---
title: "audioPlayerEndInterruption(_:)"
path: /documentation/avfaudio/avaudioplayerdelegate/audioplayerendinterruption(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayerdelegate/audioplayerendinterruption(_:)
kind: method
module: AVFAudio
platforms: "iOS 2.2+ (deprecated 6.0), iPadOS 2.2+ (deprecated 6.0), Mac Catalyst 2.2+ (deprecated 6.0), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioPlayerEndInterruption(_:)

*Instance Method*

Tells the delegate when the audio session interruption ends.

**Availability:** iOS 2.2+ (deprecated 6.0), iPadOS 2.2+ (deprecated 6.0), Mac Catalyst 2.2+ (deprecated 6.0), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioPlayerEndInterruption(_ player: AVAudioPlayer)
```

## Parameters

- `player`: The audio player with the interruption that ends.

## See Also

### Responding to audio interruptions

- [`audioPlayerBeginInterruption(_:)`](audioplayerbegininterruption(__)~77c3b0.md) — Tells the delegate when the system interrupts the audio player’s playback. *(deprecated)*
- [`audioPlayerEndInterruption(_:withOptions:)`](audioplayerendinterruption(__withoptions_)~0dd93c.md) — Tells the delegate when the audio session interruption ends with options. *(deprecated)*
- [`audioPlayerEndInterruption(_:withFlags:)`](audioplayerendinterruption(__withflags_)~2ec7e4.md) — Tells the delegate when the audio session interruption ends with flags. *(deprecated)*
