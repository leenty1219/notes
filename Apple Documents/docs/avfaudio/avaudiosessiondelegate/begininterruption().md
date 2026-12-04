---
title: "beginInterruption()"
path: /documentation/avfaudio/avaudiosessiondelegate/begininterruption()
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondelegate/begininterruption()
kind: method
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# beginInterruption()

*Instance Method*

Called after your audio session is interrupted.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
optional func beginInterruption()
```

## Discussion

By the time this interruption arrives, your audio has already stopped. Your application may be suspended or terminated following an interruption—for example, if a user chooses to take an incoming phone call. Use this method to adjust the user interface, and to save application state, as necessary.

## See Also

### Related Documentation

- [Audio Session Programming Guide](https://developer.apple.com/library/archive/documentation/Audio/Conceptual/AudioSessionProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40007875)

### Responding to session events

- [`endInterruption()`](endinterruption().md) — Called after your audio session interruption ends. *(deprecated)*
- [`endInterruption(withFlags:)`](endinterruption(withflags_)~2269b4.md) — Called after your audio session interruption ends, with flags indicating the state of the audio session. *(deprecated)*
- [`inputIsAvailableChanged(_:)`](inputisavailablechanged(__)~c87cb7.md) — Called after the availability of audio input changes on a device. *(deprecated)*
