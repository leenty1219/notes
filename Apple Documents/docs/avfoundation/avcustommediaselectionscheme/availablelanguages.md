---
title: "availableLanguages"
path: /documentation/avfoundation/avcustommediaselectionscheme/availablelanguages
url: https://developer.apple.com/documentation/avfoundation/avcustommediaselectionscheme/availablelanguages
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# availableLanguages

*Instance Property*

Provides available language choices.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var availableLanguages: [String] { get }
```

## Discussion

Each string in the array is intended to be interpreted as a BCP 47 language tag.

## See Also

### Inspecting the scheme

- [`selectors`](selectors.md) — Provides custom settings.
- [`shouldOfferLanguageSelection`](shouldofferlanguageselection.md) — Indicates whether an alternative selection interface should provide a menu of language choices.
- [`mediaPresentationSettings(for:complementaryToLanguage:settings:)`](mediapresentationsettings(for_complementarytolanguage_settings_)~03083f.md) — Provides an array of media presentation settings that can be effective at the same time as the specified language and settings for other selectors of the receiver.
