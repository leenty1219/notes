---
title: "timeZone(_:)"
path: /documentation/foundation/date/formatstyle/timezone(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/timezone(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# timeZone(_:)

*Instance Method*

Modifies the date format style to use the specified time zone format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func timeZone(_ format: Date.FormatStyle.Symbol.TimeZone = .specificName(.short)) -> Date.FormatStyle
```

## Parameters

- `format`: The time zone format style applied to the date format style.

## Return Value

A date format style modified to include the specified time zone format style.

## Discussion

Values of [`Date.FormatStyle.Symbol.TimeZone`](symbol/timezone.md) are [`exemplarLocation`](symbol/timezone/exemplarlocation.md) and [`genericLocation`](symbol/timezone/genericlocation.md).

Static methods that return [`Date.FormatStyle.Symbol.TimeZone`](symbol/timezone.md) objects include [`genericName(_:)`](symbol/timezone/genericname(__)~fdca5c.md), [`identifier(_:)`](symbol/timezone/identifier(__)~8a8cdd.md),  [`iso8601(_:)`](symbol/timezone/iso8601(__)~d2a1d1.md), [`localizedGMT(_:)`](symbol/timezone/localizedgmt(__)~8aaec4.md), and [`specificName(_:)`](symbol/timezone/specificname(__)~3c8ef7.md).

## See Also

### Specifying the Time Format

- [`hour(_:)`](hour(__)~29ee5f.md) — Modifies the date format style to use the specified hour format style.
- [`minute(_:)`](minute(__)~8c3127.md) — Modifies the date format style to use the specified minute format style.
- [`second(_:)`](second(__)~079b20.md) — Modifies the date format style to use the specified second format style.
- [`secondFraction(_:)`](secondfraction(__)~83e420.md) — Modifies the date format style to use the specified second fraction format style.
- [`Date.FormatStyle.TimeStyle`](timestyle.md) — Type that defines time styles varied in length or components included.
