---
title: "AVAudioSessionInterruptionTypeKey"
path: /documentation/avfaudio/avaudiosessioninterruptiontypekey
url: https://developer.apple.com/documentation/avfaudio/avaudiosessioninterruptiontypekey
kind: var
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+ (deprecated 27.0), watchOS 2.0+"
---

# AVAudioSessionInterruptionTypeKey

*Global Variable*

A user info key to retrieve the interruption type.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+ (deprecated 27.0), watchOS 2.0+

```swift
let AVAudioSessionInterruptionTypeKey: String
```

## Discussion

The value for this key is an [`NSNumber`](../foundation/nsnumber.md) object containing an unsigned integer that identifies the type of interruption. For a list of possible values, see [`AVAudioSession.InterruptionType`](avaudiosession/interruptiontype.md).

## See Also

### User info keys

- [`AVAudioSessionInterruptionOptionKey`](avaudiosessioninterruptionoptionkey.md) — A user info key to retrieve the interruption option.
- [`AVAudioSessionInterruptionReasonKey`](avaudiosessioninterruptionreasonkey.md) — A user info key to retrieve the interruption reason.
- [`AVAudioSessionInterruptionWasSuspendedKey`](avaudiosessioninterruptionwassuspendedkey.md) — A user info key used to determine if the interruption is due to the audio session being deactivated when the system suspended the app. *(deprecated)*
