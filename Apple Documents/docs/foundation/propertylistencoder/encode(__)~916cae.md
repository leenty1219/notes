---
title: "encode(_:)"
path: /documentation/foundation/propertylistencoder/encode(_:)
url: https://developer.apple.com/documentation/foundation/propertylistencoder/encode(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# encode(_:)

*Instance Method*

Returns a property list that represents an encoded version of the value you supply.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func encode<Value>(_ value: Value) throws -> Data where Value : Encodable
```

## Parameters

- `value`: The value to encode as a property list.

## Discussion

If there’s a problem encoding the value you supply, this method throws an error based on the type of problem:

- The value fails to encode, or contains a nested value that fails to encode—this method throws the corresponding error.
- The value can’t be encoded as a property list—this method throws the [`EncodingError.invalidValue(_:_:)`](../../swift/encodingerror/invalidvalue(____)~dd43e8.md) error.

## See Also

### Encoding

- [`init()`](init().md) — Creates a new, reusable property list encoder with the default formatting settings.
- [`encode(_:configuration:)`](encode(__configuration_)-4biuh~bd64ab.md)
- [`encode(_:configuration:)`](encode(__configuration_)-5ee8q~c3fb78.md)
