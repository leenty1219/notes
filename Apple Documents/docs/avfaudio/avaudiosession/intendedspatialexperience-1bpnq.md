---
title: "intendedSpatialExperience"
path: /documentation/avfaudio/avaudiosession/intendedspatialexperience-1bpnq
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/intendedspatialexperience-1bpnq
kind: property
module: AVFAudio
platforms: "visionOS 1.0+"
---

# intendedSpatialExperience

*Instance Property*

The spatial audio experience your app intends to provide the user.

**Availability:** visionOS 1.0+

```swift
@nonobjc var intendedSpatialExperience: any AVAudioSessionSpatialExperience { get }
```

## See Also

### Configuring the spatial experience

- [`setIntendedSpatialExperience(_:)`](setintendedspatialexperience(__)~f4f7bc.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-swift.protocol.md)
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
- [`isNowPlayingCandidate`](isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
