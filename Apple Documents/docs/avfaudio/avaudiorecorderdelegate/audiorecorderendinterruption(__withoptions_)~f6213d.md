---
title: "audioRecorderEndInterruption(_:withOptions:)"
path: /documentation/avfaudio/avaudiorecorderdelegate/audiorecorderendinterruption(_:withoptions:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorderdelegate/audiorecorderendinterruption(_:withoptions:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+ (deprecated 8.0), iPadOS 6.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# audioRecorderEndInterruption(_:withOptions:)

*Instance Method*

Tells the delegate that the audio session interruption ended with options.

**Availability:** iOS 6.0+ (deprecated 8.0), iPadOS 6.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func audioRecorderEndInterruption(_ recorder: AVAudioRecorder, withOptions flags: Int)
```

## Parameters

- `recorder`: The interrupted audio recorder.
- `flags`: The options that indicate the state of the audio session.

## See Also

### Responding to audio interruptions

- [`audioRecorderBeginInterruption(_:)`](audiorecorderbegininterruption(__)~a5c3b1.md) — Tells the delegate that the system interrupted the audio recording. *(deprecated)*
- [`audioRecorderEndInterruption(_:)`](audiorecorderendinterruption(__)~8e12c0.md) — Tells the delegate that the audio session interruption ended. *(deprecated)*
- [`audioRecorderEndInterruption(_:withFlags:)`](audiorecorderendinterruption(__withflags_)~9c6016.md) — Tells the delegate that the audio session interruption ended with flags. *(deprecated)*
