---
title: "init(_:format:lenient:)"
path: /documentation/foundation/decimal/init(_:format:lenient:)-8t5o2
url: https://developer.apple.com/documentation/foundation/decimal/init(_:format:lenient:)-8t5o2
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:format:lenient:)

*Initializer*

Creates and initializes a decimal by parsing a string according to the provided currency format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ value: String, format: Decimal.FormatStyle.Currency, lenient: Bool = true) throws
```

## Parameters

- `value`: A string that contains a formatted decimal value.
- `format`: A format style that describes currency formatting conventions used by the string. The initializer uses this format’s [`parseStrategy`](formatstyle/parsestrategy.md) to parse the string.
- `lenient`: A Boolean value that indicates whether the parse strategy should permit some discrepancies when parsing. Defaults to `true`.

## Discussion

This initializer throws an error if the format style fails to parse the string into a decimal value.

## See Also

### Creating a decimal by parsing a string

- [`init(_:format:lenient:)`](init(__format_lenient_)-6fk71~e1eb2b.md) — Creates and initializes a decimal by parsing a string according to the provided format style.
- [`init(_:format:lenient:)`](init(__format_lenient_)-3u6o6~6251d9.md) — Creates and initializes a percentage decimal by parsing a string according to the provided format style.
- [`init(string:locale:)`](init(string_locale_)~e7e6c6.md) — Creates and initializes a decimal by parsing a string according to the provided locale’s conventions.
- [`init(_:strategy:)`](init(__strategy_)~7ee167.md) — Creates and initializes a decimal by parsing an arbitrary type according to the provided parse strategy.
- [`Decimal.ParseStrategy`](parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
