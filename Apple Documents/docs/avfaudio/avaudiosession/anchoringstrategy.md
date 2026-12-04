---
title: "AVAudioSession.AnchoringStrategy"
path: /documentation/avfaudio/avaudiosession/anchoringstrategy
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/anchoringstrategy
kind: enum
module: AVFAudio
platforms: "visionOS 1.0+"
---

# AVAudioSession.AnchoringStrategy

*Enumeration*

Constants that specify how to set the origin of audio in a head-tracked spatial experience.

**Availability:** visionOS 1.0+

```swift
enum AnchoringStrategy
```

## Topics

### Anchoring strategies

- [`AVAudioSession.AnchoringStrategy.automatic`](anchoringstrategy/automatic.md) — The system determines the anchoring strategy.
- [`AVAudioSession.AnchoringStrategy.front`](anchoringstrategy/front.md) — The audio session anchors to a person’s concept of front.
- [`AVAudioSession.AnchoringStrategy.scene(identifier:)`](anchoringstrategy/scene(identifier_)~3af31c.md) — The audio session anchors to a scene.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](intendedspatialexperience-1bpnq.md) — The spatial audio experience your app intends to provide the user.
- [`setIntendedSpatialExperience(_:)`](setintendedspatialexperience(__)~f4f7bc.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-swift.protocol.md)
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`isNowPlayingCandidate`](isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
