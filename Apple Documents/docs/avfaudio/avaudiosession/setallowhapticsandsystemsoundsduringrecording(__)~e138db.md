---
title: "setAllowHapticsAndSystemSoundsDuringRecording(_:)"
path: /documentation/avfaudio/avaudiosession/setallowhapticsandsystemsoundsduringrecording(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setallowhapticsandsystemsoundsduringrecording(_:)
kind: method
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setAllowHapticsAndSystemSoundsDuringRecording(_:)

*Instance Method*

Sets a Boolean value that indicates whether system sounds and haptics play while recording from audio input.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setAllowHapticsAndSystemSoundsDuringRecording(_ inValue: Bool) throws
```

## Parameters

- `inValue`: A Boolean value that indicates whether haptics and system sounds should play while recording is in progress.

## See Also

### Mixing with other audio

- [`isOtherAudioPlaying`](isotheraudioplaying.md) — A Boolean value that indicates whether another app is playing audio.
- [`secondaryAudioShouldBeSilencedHint`](secondaryaudioshouldbesilencedhint.md) — A Boolean value that indicates whether another app, with a nonmixable audio session, is playing audio.
- [`silenceSecondaryAudioHintNotification`](silencesecondaryaudiohintnotification.md) — A notification the system posts when the primary audio from other apps starts and stops.
- [`allowHapticsAndSystemSoundsDuringRecording`](allowhapticsandsystemsoundsduringrecording.md) — A Boolean value that indicates whether system sounds and haptics play while recording from audio input.
