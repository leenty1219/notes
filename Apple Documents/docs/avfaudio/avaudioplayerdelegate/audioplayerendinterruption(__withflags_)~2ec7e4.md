---
title: "audioPlayerEndInterruption(_:withFlags:)"
path: /documentation/avfaudio/avaudioplayerdelegate/audioplayerendinterruption(_:withflags:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayerdelegate/audioplayerendinterruption(_:withflags:)
kind: method
module: AVFAudio
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioPlayerEndInterruption(_:withFlags:)

*Instance Method*

Tells the delegate when the audio session interruption ends with flags.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioPlayerEndInterruption(_ player: AVAudioPlayer, withFlags flags: Int)
```

## Parameters

- `player`: The audio player with the interruption that ends.
- `flags`: The flags that indicate the state of the audio session.

## See Also

### Responding to audio interruptions

- [`audioPlayerBeginInterruption(_:)`](audioplayerbegininterruption(__)~77c3b0.md) — Tells the delegate when the system interrupts the audio player’s playback. *(deprecated)*
- [`audioPlayerEndInterruption(_:)`](audioplayerendinterruption(__)~c46844.md) — Tells the delegate when the audio session interruption ends. *(deprecated)*
- [`audioPlayerEndInterruption(_:withOptions:)`](audioplayerendinterruption(__withoptions_)~0dd93c.md) — Tells the delegate when the audio session interruption ends with options. *(deprecated)*
