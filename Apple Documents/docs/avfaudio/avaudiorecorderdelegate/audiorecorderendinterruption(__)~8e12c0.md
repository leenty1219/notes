---
title: "audioRecorderEndInterruption(_:)"
path: /documentation/avfaudio/avaudiorecorderdelegate/audiorecorderendinterruption(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorderdelegate/audiorecorderendinterruption(_:)
kind: method
module: AVFAudio
platforms: "iOS 2.2+ (deprecated 6.0), iPadOS 2.2+ (deprecated 6.0), Mac Catalyst 2.2+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioRecorderEndInterruption(_:)

*Instance Method*

Tells the delegate that the audio session interruption ended.

**Availability:** iOS 2.2+ (deprecated 6.0), iPadOS 2.2+ (deprecated 6.0), Mac Catalyst 2.2+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioRecorderEndInterruption(_ recorder: AVAudioRecorder)
```

## Parameters

- `recorder`: The interrupted audio recorder.

## See Also

### Responding to audio interruptions

- [`audioRecorderBeginInterruption(_:)`](audiorecorderbegininterruption(__)~a5c3b1.md) — Tells the delegate that the system interrupted the audio recording. *(deprecated)*
- [`audioRecorderEndInterruption(_:withOptions:)`](audiorecorderendinterruption(__withoptions_)~f6213d.md) — Tells the delegate that the audio session interruption ended with options. *(deprecated)*
- [`audioRecorderEndInterruption(_:withFlags:)`](audiorecorderendinterruption(__withflags_)~9c6016.md) — Tells the delegate that the audio session interruption ended with flags. *(deprecated)*
