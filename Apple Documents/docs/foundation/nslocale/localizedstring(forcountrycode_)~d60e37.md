---
title: "localizedString(forCountryCode:)"
path: /documentation/foundation/nslocale/localizedstring(forcountrycode:)
url: https://developer.apple.com/documentation/foundation/nslocale/localizedstring(forcountrycode:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# localizedString(forCountryCode:)

*Instance Method*

Returns the localized string for a country or region code.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func localizedString(forCountryCode countryCode: String) -> String?
```

## Parameters

- `countryCode`: The code of the country or region that indicates the name you want.

## Return Value

The localized name of the country or region.

## Discussion

For example, calling this method on an American English (`en_US`) locale, passing `"GB"` for `countryCode`, produces the string `"United Kingdom"`.

This method is equivalent to calling the [`displayName(forKey:value:)`](displayname(forkey_value_)~d8c370.md) method passing the [`countryCode`](key/countrycode.md) key and `countryCode` value.

## See Also

### Related Documentation

- [`isoCountryCodes`](isocountrycodes.md) — The list of known country or region codes.

### Getting Display Information About a Locale

- [`localizedString(forLocaleIdentifier:)`](localizedstring(forlocaleidentifier_)~ad6231.md) — Returns the localized string for the specified locale identifier.
- [`localizedString(forLanguageCode:)`](localizedstring(forlanguagecode_)~ae7de2.md) — Returns the localized string for the specified language code.
- [`localizedString(forScriptCode:)`](localizedstring(forscriptcode_)~de3e5c.md) — Returns the localized string for the specified script code.
- [`localizedString(forVariantCode:)`](localizedstring(forvariantcode_)~ba7391.md) — Returns the localized string for the specified variant code.
- [`localizedString(forCollationIdentifier:)`](localizedstring(forcollationidentifier_)~06f0b6.md) — Returns the localized string for the specified collation identifier.
- [`localizedString(forCollatorIdentifier:)`](localizedstring(forcollatoridentifier_)~4135b7.md) — Returns the localized string for the specified collator identifier.
- [`localizedString(forCurrencyCode:)`](localizedstring(forcurrencycode_)~195016.md) — Returns the localized string for the specified currency code.
- [`localizedString(forCalendarIdentifier:)`](localizedstring(forcalendaridentifier_)~be654c.md) — Returns the localized string for the specified calendar identifier.
- [Locale Calendar Identifiers](../locale-calendar-identifiers.md) — The types of calendars.
