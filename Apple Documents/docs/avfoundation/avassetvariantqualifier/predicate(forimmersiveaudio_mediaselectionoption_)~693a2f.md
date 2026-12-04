---
title: "predicate(forImmersiveAudio:mediaSelectionOption:)"
path: /documentation/avfoundation/avassetvariantqualifier/predicate(forimmersiveaudio:mediaselectionoption:)
url: https://developer.apple.com/documentation/avfoundation/avassetvariantqualifier/predicate(forimmersiveaudio:mediaselectionoption:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# predicate(forImmersiveAudio:mediaSelectionOption:)

*Type Method*

Creates a predicate for immersive audio.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class func predicate(forImmersiveAudio isImmersiveAudio: Bool, mediaSelectionOption: AVMediaSelectionOption?) -> NSPredicate
```

## Parameters

- `isImmersiveAudio`: 
- `mediaSelectionOption`: The media selection option for the variant.

## Return Value

A predicate object that you use to to create an [`AVAssetVariantQualifier`](../avassetvariantqualifier.md).

## Discussion

Use the returned value, along with other predicates, to express variant preferences.

## See Also

### Building predicates

- [`predicate(forAudioSampleRate:mediaSelectionOption:operatorType:)`](predicate(foraudiosamplerate_mediaselectionoption_operatortype_)~7a59ff.md) — Creates a predicate for audio sample rate.
- [`predicate(forAudioSampleRate:operatorType:)`](predicate(foraudiosamplerate_operatortype_)~29d305.md) — Creates a NSPredicate for audio sample rate which can be used with other NSPredicates to express variant preferences.
- [`predicate(forBinauralAudio:)`](predicate(forbinauralaudio_)~268fb7.md) — Creates a NSPredicate for binaural which can be used with other NSPredicates to express variant preferences.
- [`predicate(forBinauralAudio:mediaSelectionOption:)`](predicate(forbinauralaudio_mediaselectionoption_)~56e780.md) — Creates a predicate for binaural audio.
- [`predicate(forChannelCount:mediaSelectionOption:operatorType:)`](predicate(forchannelcount_mediaselectionoption_operatortype_)~0d32c1.md) — Creates a predicate with a channel count, media selection option, and operator type.
- [`predicate(forChannelCount:operatorType:)`](predicate(forchannelcount_operatortype_)~9b4691.md) — Creates a NSPredicate for audio channel count which can be used with other NSPredicates to express variant preferences.
- [`predicate(forDownmixAudio:)`](predicate(fordownmixaudio_)~4a26ce.md) — Creates a NSPredicate for immersive audio which can be used with other NSPredicates to express variant preferences.
- [`predicate(forDownmixAudio:mediaSelectionOption:)`](predicate(fordownmixaudio_mediaselectionoption_)~0b044c.md) — Creates a predicate for downmix audio.
- [`predicate(forImmersiveAudio:)`](predicate(forimmersiveaudio_)~06ab8d.md) — Creates a NSPredicate for immersive audio which can be used with other NSPredicates to express variant preferences.
- [`predicate(forPresentationHeight:operatorType:)`](predicate(forpresentationheight_operatortype_)~bfb1bf.md) — Creates a predicate with a height and operator type.
- [`predicate(forPresentationWidth:operatorType:)`](predicate(forpresentationwidth_operatortype_)~ff4452.md) — Creates a predicate with a width and operator type.
