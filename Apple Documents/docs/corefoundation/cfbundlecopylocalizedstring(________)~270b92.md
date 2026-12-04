---
title: "CFBundleCopyLocalizedString(_:_:_:_:)"
path: /documentation/corefoundation/cfbundlecopylocalizedstring(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopylocalizedstring(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyLocalizedString(_:_:_:_:)

*Function*

Returns a localized string from a bundle’s strings file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyLocalizedString(_ bundle: CFBundle!, _ key: CFString!, _ value: CFString!, _ tableName: CFString!) -> CFString!
```

## Parameters

- `bundle`: The bundle to examine.
- `key`: The key for the localized string to retrieve. This key will be used to look up the localized string in the strings file. Typically the key is identical to the value of the localized string in the development language.
- `value`: A default value to return if no value exists for `key`.
- `tableName`: The name of the strings file to search. The name should not include the `strings` filename extension. The case of the string must match that of the file name, even on file systems (such as HFS+) that are not case sensitive with regards to file names

## Return Value

A CFString object that contains the localized string. If no value exists for `key`, returns `value` unless `value` is `NULL` or an empty string, in which case `key` is returned instead. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This is the base function from which the other localized string macros are derived. In general you should not use this function because the `genstrings` development tool only recognizes the macro version of this call when generating strings files. See [`CFCopyLocalizedString`](cfcopylocalizedstring.md) for details on how to use these macros.

## See Also

### Managing Localizations

- [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) — Returns an array containing a bundle’s localizations.
- [`CFBundleCopyLocalizationsForPreferences(_:_:)`](cfbundlecopylocalizationsforpreferences(____)~5a875c.md) — Given an array of possible localizations and preferred locations, returns the one or more of them that CFBundle would use, without reference to the current application context.
- [`CFBundleCopyLocalizationsForURL(_:)`](cfbundlecopylocalizationsforurl(__)~25a8dc.md) — Returns an array containing the localizations for a bundle or executable at a particular location.
- [`CFBundleCopyPreferredLocalizationsFromArray(_:)`](cfbundlecopypreferredlocalizationsfromarray(__)~da4cea.md) — Given an array of possible localizations, returns the one or more of them that CFBundle would use in the current application context.
