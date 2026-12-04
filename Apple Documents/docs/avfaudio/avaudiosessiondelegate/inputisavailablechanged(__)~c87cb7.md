---
title: "inputIsAvailableChanged(_:)"
path: /documentation/avfaudio/avaudiosessiondelegate/inputisavailablechanged(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondelegate/inputisavailablechanged(_:)
kind: method
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# inputIsAvailableChanged(_:)

*Instance Method*

Called after the availability of audio input changes on a device.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
optional func inputIsAvailableChanged(_ isInputAvailable: Bool)
```

## Parameters

- `isInputAvailable`: [`true`](../../swift/true.md) if audio input is now available, or [`false`](../../swift/false.md) if it is not.

## See Also

### Responding to session events

- [`beginInterruption()`](begininterruption().md) — Called after your audio session is interrupted. *(deprecated)*
- [`endInterruption()`](endinterruption().md) — Called after your audio session interruption ends. *(deprecated)*
- [`endInterruption(withFlags:)`](endinterruption(withflags_)~2269b4.md) — Called after your audio session interruption ends, with flags indicating the state of the audio session. *(deprecated)*
