---
title: "allowHapticsAndSystemSoundsDuringRecording"
path: /documentation/avfaudio/avaudiosession/allowhapticsandsystemsoundsduringrecording
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/allowhapticsandsystemsoundsduringrecording
kind: property
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# allowHapticsAndSystemSoundsDuringRecording

*Instance Property*

A Boolean value that indicates whether system sounds and haptics play while recording from audio input.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var allowHapticsAndSystemSoundsDuringRecording: Bool { get }
```

## Discussion

The default value of this property is [`false`](../../swift/false.md).

## See Also

### Mixing with other audio

- [`isOtherAudioPlaying`](isotheraudioplaying.md) — A Boolean value that indicates whether another app is playing audio.
- [`secondaryAudioShouldBeSilencedHint`](secondaryaudioshouldbesilencedhint.md) — A Boolean value that indicates whether another app, with a nonmixable audio session, is playing audio.
- [`silenceSecondaryAudioHintNotification`](silencesecondaryaudiohintnotification.md) — A notification the system posts when the primary audio from other apps starts and stops.
- [`setAllowHapticsAndSystemSoundsDuringRecording(_:)`](setallowhapticsandsystemsoundsduringrecording(__)~e138db.md) — Sets a Boolean value that indicates whether system sounds and haptics play while recording from audio input.
