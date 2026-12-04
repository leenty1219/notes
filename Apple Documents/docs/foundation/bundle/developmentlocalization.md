---
title: "developmentLocalization"
path: /documentation/foundation/bundle/developmentlocalization
url: https://developer.apple.com/documentation/foundation/bundle/developmentlocalization
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# developmentLocalization

*Instance Property*

The localization for the development language.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var developmentLocalization: String? { get }
```

## Discussion

This property corresponds to the value in the `CFBundleDevelopmentRegion` key of the bundle’s property list (`Info.plist`).

## See Also

### Getting localization information

- [`localizations`](localizations.md) — A list of all the localizations contained in the bundle.
- [`preferredLocalizations`](preferredlocalizations.md) — An ordered list of preferred localizations contained in the bundle.
- [`localizedInfoDictionary`](localizedinfodictionary.md) — A dictionary with the keys from the bundle’s localized property list.
- [`preferredLocalizations(from:)`](preferredlocalizations(from_)~3b8852.md) — Returns one or more localizations from the specified list that a bundle object would use to locate resources for the current user.
- [`preferredLocalizations(from:forPreferences:)`](preferredlocalizations(from_forpreferences_)~3a8752.md) — Returns locale identifiers for which a bundle would provide localized content, given a specified list of candidates for a user’s language preferences.
