---
title: "AVAudioSession.SoundStageSize"
path: /documentation/avfaudio/avaudiosession/soundstagesize
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/soundstagesize
kind: enum
module: AVFAudio
platforms: "visionOS"
---

# AVAudioSession.SoundStageSize

*Enumeration*

Constants that specify the perceived size of sounds the audio session plays.

**Availability:** visionOS

```swift
enum SoundStageSize
```

## Topics

### Creating a sound stage size

- [`init(rawValue:)`](soundstagesize/init(rawvalue_)~856649.md)

### Choosing a sound stage size

- [`AVAudioSession.SoundStageSize.automatic`](soundstagesize/automatic.md) — The system sets the sound stage size.
- [`AVAudioSession.SoundStageSize.small`](soundstagesize/small.md) — A small sound stage.
- [`AVAudioSession.SoundStageSize.medium`](soundstagesize/medium.md) — A medium sound stage.
- [`AVAudioSession.SoundStageSize.large`](soundstagesize/large.md) — A large sound stage.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](intendedspatialexperience-1bpnq.md) — The spatial audio experience your app intends to provide the user.
- [`setIntendedSpatialExperience(_:)`](setintendedspatialexperience(__)~f4f7bc.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-swift.protocol.md)
- [`AVAudioSession.AnchoringStrategy`](anchoringstrategy.md) — Constants that specify how to set the origin of audio in a head-tracked spatial experience.
- [`isNowPlayingCandidate`](isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
