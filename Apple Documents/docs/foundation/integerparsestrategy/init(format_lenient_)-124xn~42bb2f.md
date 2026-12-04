---
title: "init(format:lenient:)"
path: /documentation/foundation/integerparsestrategy/init(format:lenient:)-124xn
url: https://developer.apple.com/documentation/foundation/integerparsestrategy/init(format:lenient:)-124xn
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(format:lenient:)

*Initializer*

Creates a parse strategy instance using the specified integer format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<Value>(format: Format, lenient: Bool = true) where Format == IntegerFormatStyle<Value>, Value : BinaryInteger
```

## Parameters

- `format`: A configured [`IntegerFormatStyle`](../integerformatstyle.md) that describes the string format to parse.
- `lenient`: A Boolean value that indicates whether the parse strategy should permit some discrepencies when parsing. Defaults to `true`.

## See Also

### Creating an integer parse strategy

- [`init(format:lenient:)`](init(format_lenient_)-7tox3~9f7b2f.md) — Creates a parse strategy instance using the specified integer currency format style.
- [`init(format:lenient:)`](init(format_lenient_)-3gbvo~c46db7.md) — Creates a parse strategy instance using the specified integer percentage format style.
