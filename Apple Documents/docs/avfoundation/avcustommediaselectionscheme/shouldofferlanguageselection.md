---
title: "shouldOfferLanguageSelection"
path: /documentation/avfoundation/avcustommediaselectionscheme/shouldofferlanguageselection
url: https://developer.apple.com/documentation/avfoundation/avcustommediaselectionscheme/shouldofferlanguageselection
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# shouldOfferLanguageSelection

*Instance Property*

Indicates whether an alternative selection interface should provide a menu of language choices.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var shouldOfferLanguageSelection: Bool { get }
```

## See Also

### Inspecting the scheme

- [`availableLanguages`](availablelanguages.md) — Provides available language choices.
- [`selectors`](selectors.md) — Provides custom settings.
- [`mediaPresentationSettings(for:complementaryToLanguage:settings:)`](mediapresentationsettings(for_complementarytolanguage_settings_)~03083f.md) — Provides an array of media presentation settings that can be effective at the same time as the specified language and settings for other selectors of the receiver.
