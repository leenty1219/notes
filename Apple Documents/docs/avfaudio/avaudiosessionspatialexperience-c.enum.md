---
title: "AVAudioSessionSpatialExperience"
path: /documentation/avfaudio/avaudiosessionspatialexperience-c.enum
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionspatialexperience-c.enum
kind: enum
module: AVFAudio
platforms: "visionOS"
---

# AVAudioSessionSpatialExperience

*Enumeration*

**Availability:** visionOS

```occ
enum AVAudioSessionSpatialExperience : NSInteger;
```

## Topics

### Choosing an experience

- [`AVAudioSessionSpatialExperienceBypassed`](avaudiosessionspatialexperience-c.enum/avaudiosessionspatialexperiencebypassed.md)
- [`AVAudioSessionSpatialExperienceFixed`](avaudiosessionspatialexperience-c.enum/avaudiosessionspatialexperiencefixed.md)
- [`AVAudioSessionSpatialExperienceHeadTracked`](avaudiosessionspatialexperience-c.enum/avaudiosessionspatialexperienceheadtracked.md)

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](avaudiosession/intendedspatialexperience-qlty.md) — The spatial audio experience your app intends to provide the user.
- [`setIntendedSpatialExperience:options:error:`](avaudiosession/setintendedspatialexperience_options_error_~06048f.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSession.SoundStageSize`](avaudiosession/soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`intendedSpatialExperienceOptions`](avaudiosession/intendedspatialexperienceoptions.md) — A dictionary of options that customize the spatial experience.
- [`AVAudioSessionSpatialExperienceOption`](avaudiosessionspatialexperienceoption.md) — A key that configures one characteristic of a spatial experience, such as its sound stage size or anchoring.
- [`isNowPlayingCandidate`](avaudiosession/isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](avaudiosession/setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
