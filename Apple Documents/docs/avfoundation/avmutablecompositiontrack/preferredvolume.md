---
title: "preferredVolume"
path: /documentation/avfoundation/avmutablecompositiontrack/preferredvolume
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/preferredvolume
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# preferredVolume

*Instance Property*

The volume the track prefers for its audible media data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var preferredVolume: Float { get set }
```

## Discussion

If not set, the value is `1.0`.

## See Also

### Configuring track properties

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the tracks is in an enabled state.
- [`naturalTimeScale`](naturaltimescale.md) — The time scale in which you can perform time-based operations without extra numerical conversion.
- [`languageCode`](languagecode.md) — The language associated with the track, as an ISO 639-2/T language code.
- [`extendedLanguageTag`](extendedlanguagetag.md) — The language tag associated with the track, as an RFC 4646 language tag.
- [`preferredTransform`](preferredtransform.md) — The preferred transformation of the visual media data for display purposes.
