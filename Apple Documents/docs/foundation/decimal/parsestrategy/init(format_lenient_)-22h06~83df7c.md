---
title: "init(format:lenient:)"
path: /documentation/foundation/decimal/parsestrategy/init(format:lenient:)-22h06
url: https://developer.apple.com/documentation/foundation/decimal/parsestrategy/init(format:lenient:)-22h06
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(format:lenient:)

*Initializer*

Creates a parse strategy instance using the specified decimal currency format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(format: Format, lenient: Bool = true)
```

## Parameters

- `format`: A configured [`Decimal.FormatStyle`](../formatstyle.md) that describes the currency string format to parse.
- `lenient`: A Boolean value that indicates whether the parse strategy should permit some discrepencies when parsing. Defaults to `true`.

## See Also

### Creating a decimal parse strategy

- [`init(format:lenient:)`](init(format_lenient_)-46ix2~cfc6a5.md) — Creates a parse strategy instance using the specified decimal format style.
- [`init(format:lenient:)`](init(format_lenient_)-36ja3~f00626.md) — Creates a parse strategy instance using the specified decimal percentage format style.
