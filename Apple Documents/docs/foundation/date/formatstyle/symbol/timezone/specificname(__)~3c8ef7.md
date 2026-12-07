---
title: "specificName(_:)"
path: /documentation/foundation/date/formatstyle/symbol/timezone/specificname(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/timezone/specificname(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# specificName(_:)

*Type Method*

Returns the specific, non-location representation of a timezone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func specificName(_ width: Date.FormatStyle.Symbol.TimeZone.Width) -> Date.FormatStyle.Symbol.TimeZone
```

## Parameters

- `width`: Specifies the width of the string result.

## Return Value

A timezone format style appropriate for the locale and specified width.

## Discussion

The value falls back to the value of [`localizedGMT(_:)`](localizedgmt(__)~8aaec4.md) with a `short` width if unavailable. For example, `PDT` ([`Date.FormatStyle.Symbol.TimeZone.Width.short`](width/short.md)), or `Pacific Daylight Time` ([`Date.FormatStyle.Symbol.TimeZone.Width.long`](width/long.md)).

## See Also

### Modifying a Time Zone

- [`genericName(_:)`](genericname(__)~fdca5c.md) — Returns the generic, non-location representation of a timezone.
- [`iso8601(_:)`](iso8601(__)~d2a1d1.md) — Creates the ISO 8601 representation of the timezone with hours, minutes, and optional seconds.
- [`localizedGMT(_:)`](localizedgmt(__)~8aaec4.md) — Returns the localized GMT format representation of a timezone.
- [`identifier(_:)`](identifier(__)~8a8cdd.md) — Returns the timezone identifier.
- [`exemplarLocation`](exemplarlocation.md) — The exemplar city for a timezone.
- [`genericLocation`](genericlocation.md) — The generic location representation of a timezone.
