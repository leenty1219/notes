---
title: "audioPlayerEndInterruption(_:withOptions:)"
path: /documentation/avfaudio/avaudioplayerdelegate/audioplayerendinterruption(_:withoptions:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayerdelegate/audioplayerendinterruption(_:withoptions:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+ (deprecated 8.0), iPadOS 6.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioPlayerEndInterruption(_:withOptions:)

*Instance Method*

Tells the delegate when the audio session interruption ends with options.

**Availability:** iOS 6.0+ (deprecated 8.0), iPadOS 6.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioPlayerEndInterruption(_ player: AVAudioPlayer, withOptions flags: Int)
```

## Parameters

- `player`: The audio player with the interruption that ends.
- `flags`: The options that indicate the state of the audio session.

## See Also

### Responding to audio interruptions

- [`audioPlayerBeginInterruption(_:)`](audioplayerbegininterruption(__)~77c3b0.md) — Tells the delegate when the system interrupts the audio player’s playback. *(deprecated)*
- [`audioPlayerEndInterruption(_:)`](audioplayerendinterruption(__)~c46844.md) — Tells the delegate when the audio session interruption ends. *(deprecated)*
- [`audioPlayerEndInterruption(_:withFlags:)`](audioplayerendinterruption(__withflags_)~2ec7e4.md) — Tells the delegate when the audio session interruption ends with flags. *(deprecated)*
