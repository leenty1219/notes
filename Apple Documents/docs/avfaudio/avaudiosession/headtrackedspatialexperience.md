---
title: "AVAudioSession.HeadTrackedSpatialExperience"
path: /documentation/avfaudio/avaudiosession/headtrackedspatialexperience
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/headtrackedspatialexperience
kind: struct
module: AVFAudio
platforms: "visionOS 1.0+"
---

# AVAudioSession.HeadTrackedSpatialExperience

*Structure*

An experience where the sound a size dictated by its sound stage and location dictated by its anchoring strategy.

**Availability:** visionOS 1.0+

```swift
struct HeadTrackedSpatialExperience
```

## Topics

### Inspecting the experience

- [`anchoringStrategy`](headtrackedspatialexperience/anchoringstrategy.md)
- [`soundStageSize`](headtrackedspatialexperience/soundstagesize.md)

## Relationships

### Conforms To

- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-swift.protocol.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Choosing an experience

- [`fixed(soundStageSize:)`](../avaudiosessionspatialexperience-swift.protocol/fixed(soundstagesize_)~724b04.md)
- [`AVAudioSession.FixedSpatialExperience`](fixedspatialexperience.md) — An experience where the sound has a size dictated by its sound stage and is head-locked relative to the user.
- [`headTracked(soundStageSize:anchoringStrategy:)`](../avaudiosessionspatialexperience-swift.protocol/headtracked(soundstagesize_anchoringstrategy_)~d03801.md)
- [`bypassed`](../avaudiosessionspatialexperience-swift.protocol/bypassed.md)
- [`AVAudioSession.BypassedSpatialExperience`](bypassedspatialexperience.md) — An experience that bypasses system-provided audio spatialization.
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
