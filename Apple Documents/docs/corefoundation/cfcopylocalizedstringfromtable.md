---
title: "CFCopyLocalizedStringFromTable"
path: /documentation/corefoundation/cfcopylocalizedstringfromtable
url: https://developer.apple.com/documentation/corefoundation/cfcopylocalizedstringfromtable
kind: macro
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCopyLocalizedStringFromTable

*Macro*

Searches the specified strings file for the string associated with the specified key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CFCopyLocalizedStringFromTable(key, tbl, comment)
```

## Parameters

- `key`: The development language version of the string. This string is used as the search key to locate the localized version of the string.
- `tbl`: The name of the strings file to search. The name should not include the `strings` filename extension. The case of the string must match that of the file name, even on file systems (such as HFS+) that are not case sensitive with regards to file names
- `comment`: A comment to provide the translators with contextual information necessary for proper translation.

## Return Value

The localized version of the requested string, or `key` if no value corresponding to `key` is found. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This is a macro variant of [`CFBundleCopyLocalizedString(_:_:_:_:)`](cfbundlecopylocalizedstring(________)~270b92.md) for use with the `genstrings` tool.

## See Also

### Managing Localizations

- [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) — Returns an array containing a bundle’s localizations.
- [`CFBundleCopyLocalizedString(_:_:_:_:)`](cfbundlecopylocalizedstring(________)~270b92.md) — Returns a localized string from a bundle’s strings file.
- [`CFBundleCopyLocalizationsForPreferences(_:_:)`](cfbundlecopylocalizationsforpreferences(____)~5a875c.md) — Given an array of possible localizations and preferred locations, returns the one or more of them that CFBundle would use, without reference to the current application context.
- [`CFBundleCopyLocalizationsForURL(_:)`](cfbundlecopylocalizationsforurl(__)~25a8dc.md) — Returns an array containing the localizations for a bundle or executable at a particular location.
- [`CFBundleCopyPreferredLocalizationsFromArray(_:)`](cfbundlecopypreferredlocalizationsfromarray(__)~da4cea.md) — Given an array of possible localizations, returns the one or more of them that CFBundle would use in the current application context.
- [`CFCopyLocalizedString`](cfcopylocalizedstring.md) — Searches the default strings file `Localizable.strings` for the string associated with the specified key.
- [`CFCopyLocalizedStringFromTableInBundle`](cfcopylocalizedstringfromtableinbundle.md) — Returns a localized version of the specified string.
- [`CFCopyLocalizedStringWithDefaultValue`](cfcopylocalizedstringwithdefaultvalue.md) — Returns a localized version of a localization string.
