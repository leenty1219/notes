---
title: "locallyAvailableLanguages"
path: /documentation/backgroundassets/assetpackmanager/locallyavailablelanguages
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/locallyavailablelanguages
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# locallyAvailableLanguages

*Instance Property*

The languages used by asset packs that are localized and are available locally.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var locallyAvailableLanguages: [Locale.Language] { get async }
```

## See Also

### Inspecting language support

- [`resolvedLanguage`](resolvedlanguage.md) — The language that best matches current preferences and for which the system automatically makes localized asset packs available locally.
- [`reconcilePreferredLanguages()`](reconcilepreferredlanguages().md) — Reconciles the set of locally available asset packs with the current preferred languages.
