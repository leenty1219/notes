---
title: "init(wrappedValue:)"
path: /documentation/foundation/codableconfiguration/init(wrappedvalue:)
url: https://developer.apple.com/documentation/foundation/codableconfiguration/init(wrappedvalue:)
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(wrappedValue:)

*Initializer*

Creates a codable configuration wrapper for the given value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(wrappedValue: T)
```

## Parameters

- `wrappedValue`: The underlying value to make codable.

## Discussion

This initializer doesn’t take a `ConfigurationProvider.Type` parameter. As a result, it won’t compile unless the compiler can imply the provider type through other means, such as a generic expression like `@CodableConfiguration<AttributedString, FoundationAttributes>`.

For clarity, use this type’s other initializers, which take the configuration provider type as an explicit parameter.

## See Also

### Creating a Codable Configuration

- [`init(wrappedValue:from:)`](init(wrappedvalue_from_)-46oo6~357209.md) — Creates a codable configuration wrapper for the given value, using the given configuration provider type.
- [`init(wrappedValue:from:)`](init(wrappedvalue_from_)-8mkxk~d52559.md) — Creates a codable configuration wrapper for the given value, using given configuration provider type identified by key path.
