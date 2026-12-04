---
title: "CFBundleCopyPreferredLocalizationsFromArray(_:)"
path: /documentation/corefoundation/cfbundlecopypreferredlocalizationsfromarray(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopypreferredlocalizationsfromarray(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyPreferredLocalizationsFromArray(_:)

*Function*

Given an array of possible localizations, returns the one or more of them that CFBundle would use in the current application context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyPreferredLocalizationsFromArray(_ locArray: CFArray!) -> CFArray!
```

## Parameters

- `locArray`: An array of possible localizations.

## Return Value

A subset of `locArray` that CFBundle would use in the current application context. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

You can obtain `locArray` using the [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) function.

## See Also

### Managing Localizations

- [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) — Returns an array containing a bundle’s localizations.
- [`CFBundleCopyLocalizedString(_:_:_:_:)`](cfbundlecopylocalizedstring(________)~270b92.md) — Returns a localized string from a bundle’s strings file.
- [`CFBundleCopyLocalizationsForPreferences(_:_:)`](cfbundlecopylocalizationsforpreferences(____)~5a875c.md) — Given an array of possible localizations and preferred locations, returns the one or more of them that CFBundle would use, without reference to the current application context.
- [`CFBundleCopyLocalizationsForURL(_:)`](cfbundlecopylocalizationsforurl(__)~25a8dc.md) — Returns an array containing the localizations for a bundle or executable at a particular location.
