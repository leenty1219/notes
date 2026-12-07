---
title: "init(wrappedValue:from:)"
path: /documentation/foundation/codableconfiguration/init(wrappedvalue:from:)-46oo6
url: https://developer.apple.com/documentation/foundation/codableconfiguration/init(wrappedvalue:from:)-46oo6
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(wrappedValue:from:)

*Initializer*

Creates a codable configuration wrapper for the given value, using the given configuration provider type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(wrappedValue: T, from configurationProvider: ConfigurationProvider.Type)
```

## Parameters

- `wrappedValue`: The underlying value to make codable, using data from the configuration provider.
- `configurationProvider`: The type of the configuration provider, which provides additional information to encode `wrappedValue`.

## See Also

### Creating a Codable Configuration

- [`init(wrappedValue:)`](init(wrappedvalue_)~f7c22f.md) — Creates a codable configuration wrapper for the given value.
- [`init(wrappedValue:from:)`](init(wrappedvalue_from_)-8mkxk~d52559.md) — Creates a codable configuration wrapper for the given value, using given configuration provider type identified by key path.
