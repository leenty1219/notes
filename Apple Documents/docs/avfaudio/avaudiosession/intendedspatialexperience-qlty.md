---
title: "intendedSpatialExperience"
path: /documentation/avfaudio/avaudiosession/intendedspatialexperience-qlty
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/intendedspatialexperience-qlty
kind: property
module: AVFAudio
platforms: "visionOS 1.0+"
---

# intendedSpatialExperience

*Instance Property*

The spatial audio experience your app intends to provide the user.

**Availability:** visionOS 1.0+

```occ
@property (nonatomic, readonly) AVAudioSessionSpatialExperience intendedSpatialExperience;
```

## See Also

### Configuring the spatial experience

- [`setIntendedSpatialExperience:options:error:`](setintendedspatialexperience_options_error_~06048f.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-c.enum.md)
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`intendedSpatialExperienceOptions`](intendedspatialexperienceoptions.md) — A dictionary of options that customize the spatial experience.
- [`AVAudioSessionSpatialExperienceOption`](../avaudiosessionspatialexperienceoption.md) — A key that configures one characteristic of a spatial experience, such as its sound stage size or anchoring.
- [`isNowPlayingCandidate`](isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
