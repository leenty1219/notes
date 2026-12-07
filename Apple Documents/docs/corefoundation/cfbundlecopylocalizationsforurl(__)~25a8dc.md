---
title: "CFBundleCopyLocalizationsForURL(_:)"
path: /documentation/corefoundation/cfbundlecopylocalizationsforurl(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopylocalizationsforurl(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyLocalizationsForURL(_:)

*Function*

Returns an array containing the localizations for a bundle or executable at a particular location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyLocalizationsForURL(_ url: CFURL!) -> CFArray!
```

## Parameters

- `url`: The location of a bundle’s localizations.

## Return Value

An array containing the localizations available at `url`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

For a directory URL, this is equivalent to calling the [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) function on the corresponding bundle. For a plain file URL representing an unbundled application, this will attempt to determine its localizations using the [`kCFBundleLocalizationsKey`](kcfbundlelocalizationskey.md) and [`kCFBundleDevelopmentRegionKey`](kcfbundledevelopmentregionkey.md) keys in the dictionary returned by [`CFBundleCopyInfoDictionaryForURL(_:)`](cfbundlecopyinfodictionaryforurl(__)~756151.md), or a `vers` resource if those are not present.

## See Also

### Managing Localizations

- [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) — Returns an array containing a bundle’s localizations.
- [`CFBundleCopyLocalizedString(_:_:_:_:)`](cfbundlecopylocalizedstring(________)~270b92.md) — Returns a localized string from a bundle’s strings file.
- [`CFBundleCopyLocalizationsForPreferences(_:_:)`](cfbundlecopylocalizationsforpreferences(____)~5a875c.md) — Given an array of possible localizations and preferred locations, returns the one or more of them that CFBundle would use, without reference to the current application context.
- [`CFBundleCopyPreferredLocalizationsFromArray(_:)`](cfbundlecopypreferredlocalizationsfromarray(__)~da4cea.md) — Given an array of possible localizations, returns the one or more of them that CFBundle would use in the current application context.
