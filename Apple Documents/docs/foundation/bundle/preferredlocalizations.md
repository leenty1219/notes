---
title: "preferredLocalizations"
path: /documentation/foundation/bundle/preferredlocalizations
url: https://developer.apple.com/documentation/foundation/bundle/preferredlocalizations
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# preferredLocalizations

*Instance Property*

An ordered list of preferred localizations contained in the bundle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var preferredLocalizations: [String] { get }
```

## Discussion

An array of [`NSString`](../nsstring.md) objects containing language IDs for localizations in the bundle. The strings are ordered according to the user’s language preferences and available localizations.

## See Also

### Getting localization information

- [`localizations`](localizations.md) — A list of all the localizations contained in the bundle.
- [`developmentLocalization`](developmentlocalization.md) — The localization for the development language.
- [`localizedInfoDictionary`](localizedinfodictionary.md) — A dictionary with the keys from the bundle’s localized property list.
- [`preferredLocalizations(from:)`](preferredlocalizations(from_)~3b8852.md) — Returns one or more localizations from the specified list that a bundle object would use to locate resources for the current user.
- [`preferredLocalizations(from:forPreferences:)`](preferredlocalizations(from_forpreferences_)~3a8752.md) — Returns locale identifiers for which a bundle would provide localized content, given a specified list of candidates for a user’s language preferences.
