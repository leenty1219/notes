---
title: "audioRecorderBeginInterruption(_:)"
path: /documentation/avfaudio/avaudiorecorderdelegate/audiorecorderbegininterruption(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorderdelegate/audiorecorderbegininterruption(_:)
kind: method
module: AVFAudio
platforms: "iOS 2.2+ (deprecated 8.0), iPadOS 2.2+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioRecorderBeginInterruption(_:)

*Instance Method*

Tells the delegate that the system interrupted the audio recording.

**Availability:** iOS 2.2+ (deprecated 8.0), iPadOS 2.2+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioRecorderBeginInterruption(_ recorder: AVAudioRecorder)
```

## Parameters

- `recorder`: The interrupted audio recorder.

## See Also

### Responding to audio interruptions

- [`audioRecorderEndInterruption(_:)`](audiorecorderendinterruption(__)~8e12c0.md) — Tells the delegate that the audio session interruption ended. *(deprecated)*
- [`audioRecorderEndInterruption(_:withOptions:)`](audiorecorderendinterruption(__withoptions_)~f6213d.md) — Tells the delegate that the audio session interruption ended with options. *(deprecated)*
- [`audioRecorderEndInterruption(_:withFlags:)`](audiorecorderendinterruption(__withflags_)~9c6016.md) — Tells the delegate that the audio session interruption ended with flags. *(deprecated)*
