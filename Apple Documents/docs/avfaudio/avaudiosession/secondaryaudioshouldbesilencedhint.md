---
title: "secondaryAudioShouldBeSilencedHint"
path: /documentation/avfaudio/avaudiosession/secondaryaudioshouldbesilencedhint
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/secondaryaudioshouldbesilencedhint
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# secondaryAudioShouldBeSilencedHint

*Instance Property*

A Boolean value that indicates whether another app, with a nonmixable audio session, is playing audio.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var secondaryAudioShouldBeSilencedHint: Bool { get }
```

## Discussion

Use this property as a hint to silence audio that’s secondary to the functionality of the app. For example, in a game that uses the [`ambient`](category-swift.struct/ambient.md) category, you can use this property to mute the soundtrack while leaving sound effects unmuted.

## See Also

### Mixing with other audio

- [`isOtherAudioPlaying`](isotheraudioplaying.md) — A Boolean value that indicates whether another app is playing audio.
- [`silenceSecondaryAudioHintNotification`](silencesecondaryaudiohintnotification.md) — A notification the system posts when the primary audio from other apps starts and stops.
- [`allowHapticsAndSystemSoundsDuringRecording`](allowhapticsandsystemsoundsduringrecording.md) — A Boolean value that indicates whether system sounds and haptics play while recording from audio input.
- [`setAllowHapticsAndSystemSoundsDuringRecording(_:)`](setallowhapticsandsystemsoundsduringrecording(__)~e138db.md) — Sets a Boolean value that indicates whether system sounds and haptics play while recording from audio input.
