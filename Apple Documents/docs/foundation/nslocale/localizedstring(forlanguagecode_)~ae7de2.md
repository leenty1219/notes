---
title: "localizedString(forLanguageCode:)"
path: /documentation/foundation/nslocale/localizedstring(forlanguagecode:)
url: https://developer.apple.com/documentation/foundation/nslocale/localizedstring(forlanguagecode:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# localizedString(forLanguageCode:)

*Instance Method*

Returns the localized string for the specified language code.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func localizedString(forLanguageCode languageCode: String) -> String?
```

## Parameters

- `languageCode`: The language code indicating the language whose name you want.

## Return Value

The localized name of the language.

## Discussion

For example, calling this method on an American English (`en_US`) locale, passing `"zh"` for `languageCode`, produces the string `"Chinese"`.

This method is equivalent to calling the [`displayName(forKey:value:)`](displayname(forkey_value_)~d8c370.md) method passing the [`languageCode`](key/languagecode.md) key and `languageCode` value.

## See Also

### Related Documentation

- [`isoLanguageCodes`](isolanguagecodes.md) — The list of known language codes.

### Getting Display Information About a Locale

- [`localizedString(forLocaleIdentifier:)`](localizedstring(forlocaleidentifier_)~ad6231.md) — Returns the localized string for the specified locale identifier.
- [`localizedString(forCountryCode:)`](localizedstring(forcountrycode_)~d60e37.md) — Returns the localized string for a country or region code.
- [`localizedString(forScriptCode:)`](localizedstring(forscriptcode_)~de3e5c.md) — Returns the localized string for the specified script code.
- [`localizedString(forVariantCode:)`](localizedstring(forvariantcode_)~ba7391.md) — Returns the localized string for the specified variant code.
- [`localizedString(forCollationIdentifier:)`](localizedstring(forcollationidentifier_)~06f0b6.md) — Returns the localized string for the specified collation identifier.
- [`localizedString(forCollatorIdentifier:)`](localizedstring(forcollatoridentifier_)~4135b7.md) — Returns the localized string for the specified collator identifier.
- [`localizedString(forCurrencyCode:)`](localizedstring(forcurrencycode_)~195016.md) — Returns the localized string for the specified currency code.
- [`localizedString(forCalendarIdentifier:)`](localizedstring(forcalendaridentifier_)~be654c.md) — Returns the localized string for the specified calendar identifier.
- [Locale Calendar Identifiers](../locale-calendar-identifiers.md) — The types of calendars.
