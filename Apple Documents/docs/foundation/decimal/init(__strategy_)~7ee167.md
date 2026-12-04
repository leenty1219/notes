---
title: "init(_:strategy:)"
path: /documentation/foundation/decimal/init(_:strategy:)
url: https://developer.apple.com/documentation/foundation/decimal/init(_:strategy:)
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:strategy:)

*Initializer*

Creates and initializes a decimal by parsing an arbitrary type according to the provided parse strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S>(_ value: S.ParseInput, strategy: S) throws where S : ParseStrategy, S.ParseOutput == Decimal
```

## Parameters

- `value`: An instance of `strategy`’s input type.
- `strategy`: A parse strategy that describes how the parser converts the string to a decimal value.

## See Also

### Creating a decimal by parsing a string

- [`init(_:format:lenient:)`](init(__format_lenient_)-6fk71~e1eb2b.md) — Creates and initializes a decimal by parsing a string according to the provided format style.
- [`init(_:format:lenient:)`](init(__format_lenient_)-8t5o2~70c071.md) — Creates and initializes a decimal by parsing a string according to the provided currency format style.
- [`init(_:format:lenient:)`](init(__format_lenient_)-3u6o6~6251d9.md) — Creates and initializes a percentage decimal by parsing a string according to the provided format style.
- [`init(string:locale:)`](init(string_locale_)~e7e6c6.md) — Creates and initializes a decimal by parsing a string according to the provided locale’s conventions.
- [`Decimal.ParseStrategy`](parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
