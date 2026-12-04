---
title: "AVAudioSessionInterruptionWasSuspendedKey"
path: /documentation/avfaudio/avaudiosessioninterruptionwassuspendedkey
url: https://developer.apple.com/documentation/avfaudio/avaudiosessioninterruptionwassuspendedkey
kind: var
module: AVFAudio
platforms: "iOS 10.3+ (deprecated 14.5), iPadOS 10.3+ (deprecated 14.5), Mac Catalyst 13.1+ (deprecated 14.5), macOS, tvOS 10.3+ (deprecated 14.5), visionOS 1.0+ (deprecated 1.0), watchOS 3.2+ (deprecated 7.3)"
---

# AVAudioSessionInterruptionWasSuspendedKey

*Global Variable*

A user info key used to determine if the interruption is due to the audio session being deactivated when the system suspended the app.

**Availability:** iOS 10.3+ (deprecated 14.5), iPadOS 10.3+ (deprecated 14.5), Mac Catalyst 13.1+ (deprecated 14.5), macOS, tvOS 10.3+ (deprecated 14.5), visionOS 1.0+ (deprecated 1.0), watchOS 3.2+ (deprecated 7.3)

```swift
let AVAudioSessionInterruptionWasSuspendedKey: String
```

## Discussion

This [`userInfo`](../foundation/nsnotification/userinfo.md) key is present only in [`AVAudioSession.InterruptionType.began`](avaudiosession/interruptiontype/began.md) interruption events, where the interruption is a direct result of the operating system suspending the app. Its associated value is a Boolean [`NSNumber`](../foundation/nsnumber.md), where a [`true`](../swift/true.md) value indicates that the interruption is due to the system suspending the app, rather than being interrupted by another audio session.

## See Also

### User info keys

- [`AVAudioSessionInterruptionTypeKey`](avaudiosessioninterruptiontypekey.md) — A user info key to retrieve the interruption type.
- [`AVAudioSessionInterruptionOptionKey`](avaudiosessioninterruptionoptionkey.md) — A user info key to retrieve the interruption option.
- [`AVAudioSessionInterruptionReasonKey`](avaudiosessioninterruptionreasonkey.md) — A user info key to retrieve the interruption reason.
