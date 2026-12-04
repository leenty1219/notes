---
title: "encode(_:configuration:)"
path: /documentation/foundation/propertylistencoder/encode(_:configuration:)-4biuh
url: https://developer.apple.com/documentation/foundation/propertylistencoder/encode(_:configuration:)-4biuh
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# encode(_:configuration:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func encode<T, C>(_ value: T, configuration: C.Type) throws -> Data where T : EncodableWithConfiguration, C : EncodingConfigurationProviding, T.EncodingConfiguration == C.EncodingConfiguration
```

## See Also

### Encoding

- [`init()`](init().md) — Creates a new, reusable property list encoder with the default formatting settings.
- [`encode(_:)`](encode(__)~916cae.md) — Returns a property list that represents an encoded version of the value you supply.
- [`encode(_:configuration:)`](encode(__configuration_)-5ee8q~c3fb78.md)
