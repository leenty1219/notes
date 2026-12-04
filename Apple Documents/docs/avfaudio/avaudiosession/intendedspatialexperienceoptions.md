---
title: "intendedSpatialExperienceOptions"
path: /documentation/avfaudio/avaudiosession/intendedspatialexperienceoptions
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/intendedspatialexperienceoptions
kind: property
module: AVFAudio
platforms: "visionOS 1.0+"
---

# intendedSpatialExperienceOptions

*Instance Property*

A dictionary of options that customize the spatial experience.

**Availability:** visionOS 1.0+

```occ
@property (nonatomic, readonly, nullable) NSDictionary<NSString *,id> * intendedSpatialExperienceOptions;
```

## See Also

### Configuring the spatial experience

- [`intendedSpatialExperience`](intendedspatialexperience-qlty.md) — The spatial audio experience your app intends to provide the user.
- [`setIntendedSpatialExperience:options:error:`](setintendedspatialexperience_options_error_~06048f.md) — Sets the spatial audio experience your app intends to provide the user.
- [`AVAudioSessionSpatialExperience`](../avaudiosessionspatialexperience-c.enum.md)
- [`AVAudioSession.SoundStageSize`](soundstagesize.md) — Constants that specify the perceived size of sounds the audio session plays.
- [`AVAudioSessionSpatialExperienceOption`](../avaudiosessionspatialexperienceoption.md) — A key that configures one characteristic of a spatial experience, such as its sound stage size or anchoring.
- [`isNowPlayingCandidate`](isnowplayingcandidate.md) — A Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
- [`setIsNowPlayingCandidate(_:)`](setisnowplayingcandidate(__)~7e110f.md) — Sets a Boolean value that indicates whether the audio session is a candidate to be the Now Playing session.
