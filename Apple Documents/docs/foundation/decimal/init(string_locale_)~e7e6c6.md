---
title: "init(string:locale:)"
path: /documentation/foundation/decimal/init(string:locale:)
url: https://developer.apple.com/documentation/foundation/decimal/init(string:locale:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:locale:)

*Initializer*

Creates and initializes a decimal by parsing a string according to the provided locale’s conventions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(string: String, locale: Locale? = nil)
```

## Parameters

- `string`: A string containing a formatted decimal value.
- `locale`: A locale that indicates the formatting conventions used by `string`.

## See Also

### Creating a decimal by parsing a string

- [`init(_:format:lenient:)`](init(__format_lenient_)-6fk71~e1eb2b.md) — Creates and initializes a decimal by parsing a string according to the provided format style.
- [`init(_:format:lenient:)`](init(__format_lenient_)-8t5o2~70c071.md) — Creates and initializes a decimal by parsing a string according to the provided currency format style.
- [`init(_:format:lenient:)`](init(__format_lenient_)-3u6o6~6251d9.md) — Creates and initializes a percentage decimal by parsing a string according to the provided format style.
- [`init(_:strategy:)`](init(__strategy_)~7ee167.md) — Creates and initializes a decimal by parsing an arbitrary type according to the provided parse strategy.
- [`Decimal.ParseStrategy`](parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
