---
title: "allowedSubtitleOptionLanguages"
path: /documentation/avkit/avplayerviewcontroller/allowedsubtitleoptionlanguages
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/allowedsubtitleoptionlanguages
kind: property
module: AVKit
platforms: "tvOS 9.0+"
---

# allowedSubtitleOptionLanguages

*Instance Property*

An array of language codes that restrict the set of subtitle languages available.

**Availability:** tvOS 9.0+

```swift
var allowedSubtitleOptionLanguages: [String]? { get set }
```

## Discussion

When this property value is `nil` (the default), the player view controller UI presents all available subtitle options. The Auto subtitle option is only available when this property value is `nil` and [`requiresFullSubtitles`](requiresfullsubtitles.md) is `false`.

To allow only a restricted subset of subtitles, set this property value to an array of BCP 47 language codes. Restricting the set of subtitle languages makes the Auto option unavailable.

## See Also

### Managing subtitles

- [`requiresFullSubtitles`](requiresfullsubtitles.md) — A Boolean value that indicates whether someone can disable the display of subtitles.
- [`mediaCharacteristicsForSupportedCustomMediaSelectionSchemes`](mediacharacteristicsforsupportedcustommediaselectionschemes.md)
