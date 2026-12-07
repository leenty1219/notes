---
title: "localizedString(forCurrencyCode:)"
path: /documentation/foundation/locale/localizedstring(forcurrencycode:)
url: https://developer.apple.com/documentation/foundation/locale/localizedstring(forcurrencycode:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forCurrencyCode:)

*Instance Method*

Returns a localized string for a specified ISO 4217 currency code.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func localizedString(forCurrencyCode currencyCode: String) -> String?
```

## Discussion

For example, in the “en” locale, the result for `"USD"` is `"US Dollar"`.

## See Also

### Getting display information about a locale

- [`localizedString(for:)`](localizedstring(for_)~1a125a.md) — Returns a localized string for a specified calendar.
- [`localizedString(forCollationIdentifier:)`](localizedstring(forcollationidentifier_)~06f0b6.md) — Returns a localized string for a specified ICU collation identifier.
- [`localizedString(forCollatorIdentifier:)`](localizedstring(forcollatoridentifier_)~4135b7.md) — Returns a localized string for a specified ICU collator identifier.
- [`localizedString(forIdentifier:)`](localizedstring(foridentifier_)~dd0dd6.md) — Returns a localized string for a specified locale identifier.
- [`localizedString(forLanguageCode:)`](localizedstring(forlanguagecode_)~ae7de2.md) — Returns a localized string for a specified language code.
- [`localizedString(forRegionCode:)`](localizedstring(forregioncode_)~1b15f9.md) — Returns a localized string for a specified region code.
- [`localizedString(forScriptCode:)`](localizedstring(forscriptcode_)~de3e5c.md) — Returns a localized string for a specified script code.
- [`localizedString(forVariantCode:)`](localizedstring(forvariantcode_)~ba7391.md) — Returns a localized string for a specified variant code.
