---
title: "AVAudioSessionSpatialExperience"
path: /documentation/avfaudio/avaudiosessionspatialexperience-swift.protocol
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionspatialexperience-swift.protocol
kind: protocol
module: AVFAudio
platforms: "visionOS 1.0+"
---

# AVAudioSessionSpatialExperience

*Protocol*

**Availability:** visionOS 1.0+

```swift
protocol AVAudioSessionSpatialExperience
```

## Topics

### Choosing an experience

- [`fixed(soundStageSize:)`](avaudiosessionspatialexperience-swift.protocol/fixed(soundstagesize_)~724b04.md)
- [`AVAudioSession.FixedSpatialExperience`](avaudiosession/fixedspatialexperience.md) — An experience where the sound has a size dictated by its sound stage and is head-locked relative to the user.
- [`headTracked(soundStageSize:anchoringStrategy:)`](avaudiosessionspatialexperience-swift.protocol/headtracked(soundstagesize_anchoringstrategy_)~d03801.md)
- [`AVAudioSession.HeadTrackedSpatialExperience`](avaudiosession/headtrackedspatialexperience.md) — An experience where the sound a size dictated by its sound stage and location dictated by its anchoring strategy.
- [`bypassed`](avaudiosessionspatialexperience-swift.protocol/bypassed.md)
- [`AVAudioSession.BypassedSpatialExperience`](avaudiosession/bypassedspatialexperience.md) — An experience that bypasses system-provided audio spatialization.
- [`AVAudioSession.SoundStageSize`](avaudiosession/soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](avaudiosession/anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.

## Relationships

### Conforming Types

- [`AVAudioSession.BypassedSpatialExperience`](avaudiosession/bypassedspatialexperience.md) — An experience that bypasses system-provided audio spatialization.
- [`AVAudioSession.FixedSpatialExperience`](avaudiosession/fixedspatialexperience.md) — An experience where the sound has a size dictated by its sound stage and is head-locked relative to the user.
- [`AVAudioSession.HeadTrackedSpatialExperience`](avaudiosession/headtrackedspatialexperience.md) — An experience where the sound a size dictated by its sound stage and location dictated by its anchoring strategy.

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](avaudiosession/intendedspatialexperience-1bpnq.md) — The spatial audio experience your app intends to provide the user.
- [`setIntendedSpatialExperience(_:)`](avaudiosession/setintendedspatialexperience(__)~f4f7bc.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSession.SoundStageSize`](avaudiosession/soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](avaudiosession/anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
- [`isNowPlayingCandidate`](avaudiosession/isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](avaudiosession/setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
