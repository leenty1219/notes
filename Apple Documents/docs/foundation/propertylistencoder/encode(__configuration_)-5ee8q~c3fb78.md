---
title: "encode(_:configuration:)"
path: /documentation/foundation/propertylistencoder/encode(_:configuration:)-5ee8q
url: https://developer.apple.com/documentation/foundation/propertylistencoder/encode(_:configuration:)-5ee8q
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# encode(_:configuration:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func encode<T>(_ value: T, configuration: T.EncodingConfiguration) throws -> Data where T : EncodableWithConfiguration
```

## See Also

### Encoding

- [`init()`](init().md) — Creates a new, reusable property list encoder with the default formatting settings.
- [`encode(_:)`](encode(__)~916cae.md) — Returns a property list that represents an encoded version of the value you supply.
- [`encode(_:configuration:)`](encode(__configuration_)-4biuh~bd64ab.md)
