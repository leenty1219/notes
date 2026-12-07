---
title: "requiresFullSubtitles"
path: /documentation/avkit/avplayerviewcontroller/requiresfullsubtitles
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/requiresfullsubtitles
kind: property
module: AVKit
platforms: "tvOS 9.0+"
---

# requiresFullSubtitles

*Instance Property*

A Boolean value that indicates whether someone can disable the display of subtitles.

**Availability:** tvOS 9.0+

```swift
var requiresFullSubtitles: Bool { get set }
```

## Discussion

When this property value is `true`, the subtitle menu doesn’t present the Off or Auto options, because subtitles are always displayed, if available.

The default value is `false`.

## See Also

### Managing subtitles

- [`allowedSubtitleOptionLanguages`](allowedsubtitleoptionlanguages.md) — An array of language codes that restrict the set of subtitle languages available.
- [`mediaCharacteristicsForSupportedCustomMediaSelectionSchemes`](mediacharacteristicsforsupportedcustommediaselectionschemes.md)
