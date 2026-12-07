---
title: "headTracked(soundStageSize:anchoringStrategy:)"
path: /documentation/avfaudio/avaudiosessionspatialexperience-swift.protocol/headtracked(soundstagesize:anchoringstrategy:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionspatialexperience-swift.protocol/headtracked(soundstagesize:anchoringstrategy:)
kind: method
module: AVFAudio
platforms: "visionOS 1.0+"
---

# headTracked(soundStageSize:anchoringStrategy:)

*Type Method*

**Availability:** visionOS 1.0+

```swift
static func headTracked(soundStageSize: AVAudioSession.SoundStageSize, anchoringStrategy: AVAudioSession.AnchoringStrategy) -> Self
```

## See Also

### Choosing an experience

- [`fixed(soundStageSize:)`](fixed(soundstagesize_)~724b04.md)
- [`AVAudioSession.FixedSpatialExperience`](../avaudiosession/fixedspatialexperience.md) — An experience where the sound has a size dictated by its sound stage and is head-locked relative to the user.
- [`AVAudioSession.HeadTrackedSpatialExperience`](../avaudiosession/headtrackedspatialexperience.md) — An experience where the sound a size dictated by its sound stage and location dictated by its anchoring strategy.
- [`bypassed`](bypassed.md)
- [`AVAudioSession.BypassedSpatialExperience`](../avaudiosession/bypassedspatialexperience.md) — An experience that bypasses system-provided audio spatialization.
- [`AVAudioSession.SoundStageSize`](../avaudiosession/soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](../avaudiosession/anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
