---
title: "localizedString(forCalendarIdentifier:)"
path: /documentation/foundation/nslocale/localizedstring(forcalendaridentifier:)
url: https://developer.apple.com/documentation/foundation/nslocale/localizedstring(forcalendaridentifier:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# localizedString(forCalendarIdentifier:)

*Instance Method*

Returns the localized string for the specified calendar identifier.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func localizedString(forCalendarIdentifier calendarIdentifier: String) -> String?
```

## Parameters

- `calendarIdentifier`: The calendar identifier indicating the calendar whose name you want. Use one of the values listed in `Calendar Identifiers`.

## Return Value

A human readable string suitable for display to the user corresponding to the given calendar.

## Discussion

For example, on an American English (`en_US`) locale, passing [`gregorian`](../nscalendar/identifier/gregorian.md) as the identifier, produces the string `"Gregorian Calendar"`.

## See Also

### Getting Display Information About a Locale

- [`localizedString(forLocaleIdentifier:)`](localizedstring(forlocaleidentifier_)~ad6231.md) — Returns the localized string for the specified locale identifier.
- [`localizedString(forCountryCode:)`](localizedstring(forcountrycode_)~d60e37.md) — Returns the localized string for a country or region code.
- [`localizedString(forLanguageCode:)`](localizedstring(forlanguagecode_)~ae7de2.md) — Returns the localized string for the specified language code.
- [`localizedString(forScriptCode:)`](localizedstring(forscriptcode_)~de3e5c.md) — Returns the localized string for the specified script code.
- [`localizedString(forVariantCode:)`](localizedstring(forvariantcode_)~ba7391.md) — Returns the localized string for the specified variant code.
- [`localizedString(forCollationIdentifier:)`](localizedstring(forcollationidentifier_)~06f0b6.md) — Returns the localized string for the specified collation identifier.
- [`localizedString(forCollatorIdentifier:)`](localizedstring(forcollatoridentifier_)~4135b7.md) — Returns the localized string for the specified collator identifier.
- [`localizedString(forCurrencyCode:)`](localizedstring(forcurrencycode_)~195016.md) — Returns the localized string for the specified currency code.
- [Locale Calendar Identifiers](../locale-calendar-identifiers.md) — The types of calendars.
