---
title: "localeIdentifier(fromComponents:)"
path: /documentation/foundation/nslocale/localeidentifier(fromcomponents:)
url: https://developer.apple.com/documentation/foundation/nslocale/localeidentifier(fromcomponents:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localeIdentifier(fromComponents:)

*Type Method*

Returns a locale identifier from the components specified in a given dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localeIdentifier(fromComponents dict: [String : String]) -> String
```

## Parameters

- `dict`: A dictionary containing components that specify a locale. For possible values, see `NSLocale Component Keys`.

## Return Value

A locale identifier created from the components specified in `dict`.

## Discussion

This reverses the actions of [`components(fromLocaleIdentifier:)`](components(fromlocaleidentifier_)~6a7144.md), so for example the dictionary `{NSLocaleLanguageCode="en", NSLocaleCountryCode="US", NSLocaleCalendar=NSJapaneseCalendar}` becomes `"en_US@calendar=japanese"`.

## See Also

### Related Documentation

- [`isoLanguageCodes`](isolanguagecodes.md) — The list of known language codes.

### Converting Between Identifiers

- [`canonicalLocaleIdentifier(from:)`](canonicallocaleidentifier(from_)~45db72.md) — Returns the canonical identifier for a given locale identification string.
- [`components(fromLocaleIdentifier:)`](components(fromlocaleidentifier_)~6a7144.md) — Returns a dictionary that is the result of parsing a locale ID.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`localeIdentifier(fromWindowsLocaleCode:)`](localeidentifier(fromwindowslocalecode_)~c14f64.md) — Returns a locale identifier from a Windows locale code.
- [`windowsLocaleCode(fromLocaleIdentifier:)`](windowslocalecode(fromlocaleidentifier_)~89c109.md) — Returns a Window locale code from the locale identifier.
