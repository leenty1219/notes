---
title: "genericLocation"
path: /documentation/foundation/date/formatstyle/symbol/timezone/genericlocation
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/timezone/genericlocation
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# genericLocation

*Type Property*

The generic location representation of a timezone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var genericLocation: Date.FormatStyle.Symbol.TimeZone { get }
```

## Discussion

If the generic location is unavailable, the system provides the value of [`localizedGMT(_:)`](localizedgmt(__)~8aaec4.md) with a `long` width. For example, `Los Angeles Time`.

## See Also

### Modifying a Time Zone

- [`specificName(_:)`](specificname(__)~3c8ef7.md) — Returns the specific, non-location representation of a timezone.
- [`genericName(_:)`](genericname(__)~fdca5c.md) — Returns the generic, non-location representation of a timezone.
- [`iso8601(_:)`](iso8601(__)~d2a1d1.md) — Creates the ISO 8601 representation of the timezone with hours, minutes, and optional seconds.
- [`localizedGMT(_:)`](localizedgmt(__)~8aaec4.md) — Returns the localized GMT format representation of a timezone.
- [`identifier(_:)`](identifier(__)~8a8cdd.md) — Returns the timezone identifier.
- [`exemplarLocation`](exemplarlocation.md) — The exemplar city for a timezone.
