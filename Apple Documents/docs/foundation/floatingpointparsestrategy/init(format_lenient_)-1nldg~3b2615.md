---
title: "init(format:lenient:)"
path: /documentation/foundation/floatingpointparsestrategy/init(format:lenient:)-1nldg
url: https://developer.apple.com/documentation/foundation/floatingpointparsestrategy/init(format:lenient:)-1nldg
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(format:lenient:)

*Initializer*

Creates a parse strategy instance using the specified floating-point percentage format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<Value>(format: Format, lenient: Bool = true) where Format == FloatingPointFormatStyle<Value>.Percent, Value : BinaryFloatingPoint
```

## Parameters

- `format`: A configured [`FloatingPointFormatStyle.Percent`](../floatingpointformatstyle/percent.md) that describes the percent string format to parse.
- `lenient`: A Boolean value that indicates whether the parse strategy should permit some discrepencies when parsing. Defaults to `true`.

## See Also

### Creating a floating-point parse strategy

- [`init(format:lenient:)`](init(format_lenient_)-5nxey~f3378e.md) — Creates a parse strategy instance using the specified floating-point format style.
- [`init(format:lenient:)`](init(format_lenient_)-9g6wm~53d3c6.md) — Creates a parse strategy instance using the specified floating-point currency format style.
