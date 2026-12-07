---
title: "init(exactly:)"
path: /documentation/foundation/decimal/init(exactly:)
url: https://developer.apple.com/documentation/foundation/decimal/init(exactly:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(exactly:)

*Initializer*

Creates a new decimal value exactly representing the provided integer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?<T>(exactly source: T) where T : BinaryInteger
```

## Parameters

- `source`: The integer to convert.

## Discussion

If `source` isn’t representable as a `Decimal` instance, the result is `nil`.

## See Also

### Creating a decimal from an integer

- [`init(_:)`](init(__)-2tcho~22b744.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](init(__)-4gk29~a1ecb8.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](init(__)-5aznh~74b536.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](init(__)-7dmlc~fae387.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](init(__)-7a033~2c624a.md) — Creates and initializes a decimal with the provided integer value.
- [`init(integerLiteral:)`](init(integerliteral_)~bb979d.md) — Creates and initializes a decimal with the provided integer value.
