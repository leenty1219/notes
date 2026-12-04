---
title: "init(format:lenient:)"
path: /documentation/foundation/floatingpointparsestrategy/init(format:lenient:)-5nxey
url: https://developer.apple.com/documentation/foundation/floatingpointparsestrategy/init(format:lenient:)-5nxey
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(format:lenient:)

*Initializer*

Creates a parse strategy instance using the specified floating-point format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<Value>(format: Format, lenient: Bool = true) where Format == FloatingPointFormatStyle<Value>, Value : BinaryFloatingPoint
```

## Parameters

- `format`: A configured [`FloatingPointFormatStyle`](../floatingpointformatstyle.md) that describes the string format to parse.
- `lenient`: A Boolean value that indicates whether the parse strategy should permit some discrepencies when parsing. Defaults to `true`.

## See Also

### Creating a floating-point parse strategy

- [`init(format:lenient:)`](init(format_lenient_)-9g6wm~53d3c6.md) — Creates a parse strategy instance using the specified floating-point currency format style.
- [`init(format:lenient:)`](init(format_lenient_)-1nldg~3b2615.md) — Creates a parse strategy instance using the specified floating-point percentage format style.
