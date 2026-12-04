---
title: "components(fromLocaleIdentifier:)"
path: /documentation/foundation/nslocale/components(fromlocaleidentifier:)
url: https://developer.apple.com/documentation/foundation/nslocale/components(fromlocaleidentifier:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# components(fromLocaleIdentifier:)

*Type Method*

Returns a dictionary that is the result of parsing a locale ID.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func components(fromLocaleIdentifier string: String) -> [String : String]
```

## Parameters

- `string`: A locale ID, consisting of language, script, country, variant, and keyword/value pairs, for example, `"en_US@calendar=japanese"`.

## Return Value

A dictionary that is the result of parsing `string` as a locale ID. The keys are the constant NSString constants corresponding to the locale ID components, and the values correspond to constants where available. For possible values, see [`NSLocale.Key`](key.md).

## Discussion

For example, the locale identifier `"en_US@calendar=japanese"` yields a dictionary with three entries:

- [`languageCode`](key/languagecode.md) = `en`
- [`countryCode`](key/countrycode.md) = `US`
- [`calendar`](key/calendar.md) = [`NSJapaneseCalendar`](../nsjapanesecalendar.md)

## See Also

### Converting Between Identifiers

- [`canonicalLocaleIdentifier(from:)`](canonicallocaleidentifier(from_)~45db72.md) — Returns the canonical identifier for a given locale identification string.
- [`localeIdentifier(fromComponents:)`](localeidentifier(fromcomponents_)~816667.md) — Returns a locale identifier from the components specified in a given dictionary.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`localeIdentifier(fromWindowsLocaleCode:)`](localeidentifier(fromwindowslocalecode_)~c14f64.md) — Returns a locale identifier from a Windows locale code.
- [`windowsLocaleCode(fromLocaleIdentifier:)`](windowslocalecode(fromlocaleidentifier_)~89c109.md) — Returns a Window locale code from the locale identifier.
