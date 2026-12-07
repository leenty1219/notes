---
title: "isNowPlayingCandidate"
path: /documentation/avfaudio/avaudiosession/isnowplayingcandidate
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/isnowplayingcandidate
kind: property
module: AVFAudio
platforms: "visionOS 1.0+"
---

# isNowPlayingCandidate

*Instance Property*

A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.

**Availability:** visionOS 1.0+

```swift
var isNowPlayingCandidate: Bool { get }
```

## Discussion

Only a single audio session for an app can be a Now Playing candidate. Designating multiple audio sessions for the same app as Now Playing candidates results in none of them being eligible.

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](intendedspatialexperience-1bpnq.md) — The spatial audio experience your app intends to provide the user.
- [`setIntendedSpatialExperience(_:)`](setintendedspatialexperience(__)~f4f7bc.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-swift.protocol.md)
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSession.AnchoringStrategy`](anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
