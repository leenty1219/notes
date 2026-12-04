---
title: "predicate(forChannelCount:mediaSelectionOption:operatorType:)"
path: /documentation/avfoundation/avassetvariantqualifier/predicate(forchannelcount:mediaselectionoption:operatortype:)
url: https://developer.apple.com/documentation/avfoundation/avassetvariantqualifier/predicate(forchannelcount:mediaselectionoption:operatortype:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# predicate(forChannelCount:mediaSelectionOption:operatorType:)

*Type Method*

Creates a predicate with a channel count, media selection option, and operator type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
class func predicate(forChannelCount channelCount: Int, mediaSelectionOption: AVMediaSelectionOption?, operatorType: NSComparisonPredicate.Operator) -> NSPredicate
```

## Parameters

- `channelCount`: The number of channels in the variant.
- `mediaSelectionOption`: The media selection option for the variant.
- `operatorType`: The predicate operator.

## Return Value

A predicate object that you use to to create an [`AVAssetVariantQualifier`](../avassetvariantqualifier.md).

## See Also

### Building predicates

- [`predicate(forAudioSampleRate:mediaSelectionOption:operatorType:)`](predicate(foraudiosamplerate_mediaselectionoption_operatortype_)~7a59ff.md) — Creates a predicate for audio sample rate.
- [`predicate(forAudioSampleRate:operatorType:)`](predicate(foraudiosamplerate_operatortype_)~29d305.md) — Creates a NSPredicate for audio sample rate which can be used with other NSPredicates to express variant preferences.
- [`predicate(forBinauralAudio:)`](predicate(forbinauralaudio_)~268fb7.md) — Creates a NSPredicate for binaural which can be used with other NSPredicates to express variant preferences.
- [`predicate(forBinauralAudio:mediaSelectionOption:)`](predicate(forbinauralaudio_mediaselectionoption_)~56e780.md) — Creates a predicate for binaural audio.
- [`predicate(forChannelCount:operatorType:)`](predicate(forchannelcount_operatortype_)~9b4691.md) — Creates a NSPredicate for audio channel count which can be used with other NSPredicates to express variant preferences.
- [`predicate(forDownmixAudio:)`](predicate(fordownmixaudio_)~4a26ce.md) — Creates a NSPredicate for immersive audio which can be used with other NSPredicates to express variant preferences.
- [`predicate(forDownmixAudio:mediaSelectionOption:)`](predicate(fordownmixaudio_mediaselectionoption_)~0b044c.md) — Creates a predicate for downmix audio.
- [`predicate(forImmersiveAudio:)`](predicate(forimmersiveaudio_)~06ab8d.md) — Creates a NSPredicate for immersive audio which can be used with other NSPredicates to express variant preferences.
- [`predicate(forImmersiveAudio:mediaSelectionOption:)`](predicate(forimmersiveaudio_mediaselectionoption_)~693a2f.md) — Creates a predicate for immersive audio.
- [`predicate(forPresentationHeight:operatorType:)`](predicate(forpresentationheight_operatortype_)~bfb1bf.md) — Creates a predicate with a height and operator type.
- [`predicate(forPresentationWidth:operatorType:)`](predicate(forpresentationwidth_operatortype_)~ff4452.md) — Creates a predicate with a width and operator type.
