---
title: "exemplarLocation"
path: /documentation/foundation/date/formatstyle/symbol/timezone/exemplarlocation
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/timezone/exemplarlocation
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# exemplarLocation

*Type Property*

The exemplar city for a timezone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var exemplarLocation: Date.FormatStyle.Symbol.TimeZone { get }
```

## Discussion

If the exemplar city is unavailable, the system provides the localized exemplar city name for the special zone or `unknown`. For example, `Los Angeles`.

## See Also

### Modifying a Time Zone

- [`specificName(_:)`](specificname(__)~3c8ef7.md) — Returns the specific, non-location representation of a timezone.
- [`genericName(_:)`](genericname(__)~fdca5c.md) — Returns the generic, non-location representation of a timezone.
- [`iso8601(_:)`](iso8601(__)~d2a1d1.md) — Creates the ISO 8601 representation of the timezone with hours, minutes, and optional seconds.
- [`localizedGMT(_:)`](localizedgmt(__)~8aaec4.md) — Returns the localized GMT format representation of a timezone.
- [`identifier(_:)`](identifier(__)~8a8cdd.md) — Returns the timezone identifier.
- [`genericLocation`](genericlocation.md) — The generic location representation of a timezone.
