---
title: "localizedString(forCollatorIdentifier:)"
path: /documentation/foundation/nslocale/localizedstring(forcollatoridentifier:)
url: https://developer.apple.com/documentation/foundation/nslocale/localizedstring(forcollatoridentifier:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# localizedString(forCollatorIdentifier:)

*Instance Method*

Returns the localized string for the specified collator identifier.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func localizedString(forCollatorIdentifier collatorIdentifier: String) -> String?
```

## Parameters

- `collatorIdentifier`: The identifier for the collator whose name you want.

## Return Value

The localized name of the collator.

## Discussion

This method is equivalent to calling the [`displayName(forKey:value:)`](displayname(forkey_value_)~d8c370.md) method passing the [`collatorIdentifier`](key/collatoridentifier.md) key and `collatorIdentifier` value.

## See Also

### Getting Display Information About a Locale

- [`localizedString(forLocaleIdentifier:)`](localizedstring(forlocaleidentifier_)~ad6231.md) — Returns the localized string for the specified locale identifier.
- [`localizedString(forCountryCode:)`](localizedstring(forcountrycode_)~d60e37.md) — Returns the localized string for a country or region code.
- [`localizedString(forLanguageCode:)`](localizedstring(forlanguagecode_)~ae7de2.md) — Returns the localized string for the specified language code.
- [`localizedString(forScriptCode:)`](localizedstring(forscriptcode_)~de3e5c.md) — Returns the localized string for the specified script code.
- [`localizedString(forVariantCode:)`](localizedstring(forvariantcode_)~ba7391.md) — Returns the localized string for the specified variant code.
- [`localizedString(forCollationIdentifier:)`](localizedstring(forcollationidentifier_)~06f0b6.md) — Returns the localized string for the specified collation identifier.
- [`localizedString(forCurrencyCode:)`](localizedstring(forcurrencycode_)~195016.md) — Returns the localized string for the specified currency code.
- [`localizedString(forCalendarIdentifier:)`](localizedstring(forcalendaridentifier_)~be654c.md) — Returns the localized string for the specified calendar identifier.
- [Locale Calendar Identifiers](../locale-calendar-identifiers.md) — The types of calendars.
