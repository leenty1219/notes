---
title: "audioRecorderEndInterruption(_:withFlags:)"
path: /documentation/avfaudio/avaudiorecorderdelegate/audiorecorderendinterruption(_:withflags:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorderdelegate/audiorecorderendinterruption(_:withflags:)
kind: method
module: AVFAudio
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioRecorderEndInterruption(_:withFlags:)

*Instance Method*

Tells the delegate that the audio session interruption ended with flags.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioRecorderEndInterruption(_ recorder: AVAudioRecorder, withFlags flags: Int)
```

## Parameters

- `recorder`: The interrupted audio recorder.
- `flags`: The flags that indicate the state of the audio session.

## See Also

### Responding to audio interruptions

- [`audioRecorderBeginInterruption(_:)`](audiorecorderbegininterruption(__)~a5c3b1.md) — Tells the delegate that the system interrupted the audio recording. *(deprecated)*
- [`audioRecorderEndInterruption(_:)`](audiorecorderendinterruption(__)~8e12c0.md) — Tells the delegate that the audio session interruption ended. *(deprecated)*
- [`audioRecorderEndInterruption(_:withOptions:)`](audiorecorderendinterruption(__withoptions_)~f6213d.md) — Tells the delegate that the audio session interruption ended with options. *(deprecated)*
