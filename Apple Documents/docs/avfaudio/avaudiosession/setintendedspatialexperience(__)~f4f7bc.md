---
title: "setIntendedSpatialExperience(_:)"
path: /documentation/avfaudio/avaudiosession/setintendedspatialexperience(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setintendedspatialexperience(_:)
kind: method
module: AVFAudio
platforms: "visionOS 1.0+"
---

# setIntendedSpatialExperience(_:)

*Instance Method*

Sets the spatial audio experience your app intends to provide the user.

**Availability:** visionOS 1.0+

```swift
@nonobjc func setIntendedSpatialExperience(_ spatialExperience: any AVAudioSessionSpatialExperience) throws
```

## Discussion

- spatialExperience: The spatial audio experience to set.

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](intendedspatialexperience-1bpnq.md) — The spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-swift.protocol.md)
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
- [`isNowPlayingCandidate`](isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
