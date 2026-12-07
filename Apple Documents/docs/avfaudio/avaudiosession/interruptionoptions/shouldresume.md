---
title: "shouldResume"
path: /documentation/avfaudio/avaudiosession/interruptionoptions/shouldresume
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/interruptionoptions/shouldresume
kind: property
module: AVFAudio
platforms: "iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# shouldResume

*Type Property*

An option that indicates the interruption by another audio session has ended and the app can resume its audio session.

**Availability:** iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
static var shouldResume: AVAudioSession.InterruptionOptions { get }
```

## Discussion

If the interruption type is [`AVAudioSession.InterruptionType.ended`](../interruptiontype/ended.md), check for this value in the [`AVAudioSessionInterruptionOptionKey`](../../avaudiosessioninterruptionoptionkey.md) key in the `userInfo` dictionary of the [`interruptionNotification`](../interruptionnotification.md) notification. It serves as a hint that it’s appropriate for your app to resume audio playback without waiting for user input.

Apps that don’t require user input to begin audio playback (such as games) can ignore this flag and resume playback when an interruption ends.
