---
title: "availableLanguages"
path: /documentation/backgroundassets/assetpackmanifest/availablelanguages
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/availablelanguages
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# availableLanguages

*Instance Property*

The languages for which asset packs in this manifest are localized.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var availableLanguages: [Locale.Language] { get }
```

## See Also

### Inspecting asset pack localization

- [`primaryLanguage`](primarylanguage.md) — The app’s primary language as configured in App Store Connect.
- [`resolvedLanguage`](resolvedlanguage.md) — The language that best matches current preferences and for which a localized asset pack is available locally.
