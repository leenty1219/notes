---
title: "predicate(forBinauralAudio:)"
path: /documentation/avfoundation/avassetvariantqualifier/predicate(forbinauralaudio:)
url: https://developer.apple.com/documentation/avfoundation/avassetvariantqualifier/predicate(forbinauralaudio:)
kind: method
module: AVFoundation
platforms: "iOS 18.5+, iPadOS 18.5+, Mac Catalyst 18.5+, macOS 15.5+, tvOS 18.5+, visionOS 2.5+, watchOS 11.5+"
---

# predicate(forBinauralAudio:)

*Type Method*

Creates a NSPredicate for binaural which can be used with other NSPredicates to express variant preferences.

**Availability:** iOS 18.5+, iPadOS 18.5+, Mac Catalyst 18.5+, macOS 15.5+, tvOS 18.5+, visionOS 2.5+, watchOS 11.5+

```swift
class func predicate(forBinauralAudio isBinauralAudio: Bool) -> NSPredicate
```

## See Also

### Building predicates

- [`predicate(forAudioSampleRate:mediaSelectionOption:operatorType:)`](predicate(foraudiosamplerate_mediaselectionoption_operatortype_)~7a59ff.md) — Creates a predicate for audio sample rate.
- [`predicate(forAudioSampleRate:operatorType:)`](predicate(foraudiosamplerate_operatortype_)~29d305.md) — Creates a NSPredicate for audio sample rate which can be used with other NSPredicates to express variant preferences.
- [`predicate(forBinauralAudio:mediaSelectionOption:)`](predicate(forbinauralaudio_mediaselectionoption_)~56e780.md) — Creates a predicate for binaural audio.
- [`predicate(forChannelCount:mediaSelectionOption:operatorType:)`](predicate(forchannelcount_mediaselectionoption_operatortype_)~0d32c1.md) — Creates a predicate with a channel count, media selection option, and operator type.
- [`predicate(forChannelCount:operatorType:)`](predicate(forchannelcount_operatortype_)~9b4691.md) — Creates a NSPredicate for audio channel count which can be used with other NSPredicates to express variant preferences.
- [`predicate(forDownmixAudio:)`](predicate(fordownmixaudio_)~4a26ce.md) — Creates a NSPredicate for immersive audio which can be used with other NSPredicates to express variant preferences.
- [`predicate(forDownmixAudio:mediaSelectionOption:)`](predicate(fordownmixaudio_mediaselectionoption_)~0b044c.md) — Creates a predicate for downmix audio.
- [`predicate(forImmersiveAudio:)`](predicate(forimmersiveaudio_)~06ab8d.md) — Creates a NSPredicate for immersive audio which can be used with other NSPredicates to express variant preferences.
- [`predicate(forImmersiveAudio:mediaSelectionOption:)`](predicate(forimmersiveaudio_mediaselectionoption_)~693a2f.md) — Creates a predicate for immersive audio.
- [`predicate(forPresentationHeight:operatorType:)`](predicate(forpresentationheight_operatortype_)~bfb1bf.md) — Creates a predicate with a height and operator type.
- [`predicate(forPresentationWidth:operatorType:)`](predicate(forpresentationwidth_operatortype_)~ff4452.md) — Creates a predicate with a width and operator type.
