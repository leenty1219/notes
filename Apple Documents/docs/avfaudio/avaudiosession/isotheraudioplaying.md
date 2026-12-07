---
title: "isOtherAudioPlaying"
path: /documentation/avfaudio/avaudiosession/isotheraudioplaying
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/isotheraudioplaying
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isOtherAudioPlaying

*Instance Property*

A Boolean value that indicates whether another app is playing audio.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isOtherAudioPlaying: Bool { get }
```

## Discussion

This property returns [`true`](../../swift/true.md) if any other audio is playing, including audio from an app using the [`ambient`](category-swift.struct/ambient.md) category. Most apps should instead use the [`secondaryAudioShouldBeSilencedHint`](secondaryaudioshouldbesilencedhint.md) property, because it’s more restrictive when considering whether primary audio from another app is playing.

## See Also

### Mixing with other audio

- [`secondaryAudioShouldBeSilencedHint`](secondaryaudioshouldbesilencedhint.md) — A Boolean value that indicates whether another app, with a nonmixable audio session, is playing audio.
- [`silenceSecondaryAudioHintNotification`](silencesecondaryaudiohintnotification.md) — A notification the system posts when the primary audio from other apps starts and stops.
- [`allowHapticsAndSystemSoundsDuringRecording`](allowhapticsandsystemsoundsduringrecording.md) — A Boolean value that indicates whether system sounds and haptics play while recording from audio input.
- [`setAllowHapticsAndSystemSoundsDuringRecording(_:)`](setallowhapticsandsystemsoundsduringrecording(__)~e138db.md) — Sets a Boolean value that indicates whether system sounds and haptics play while recording from audio input.
