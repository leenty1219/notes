---
title: "AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute.Value"
path: /documentation/foundation/attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizednumericargumentattribute/value
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizednumericargumentattribute/value
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute.Value

*Enumeration*

The value type represented by this attribute.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum Value
```

## Overview

Each case of this enumeration provides the value type and the value itself, as an associated value.

## Topics

### Value cases

- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute.Value.uint(_:)`](value/uint(__)~88bed3.md) — An unsigned integer value.
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute.Value.int(_:)`](value/int(__)~32f178.md) — A signed integer value.
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute.Value.double(_:)`](value/double(__)~4b2663.md) — A double-precision floating point value.
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute.Value.decimal(_:)`](value/decimal(__)~77bbda.md) — A decimal value.

## Relationships

### Conforms To

- [`Decodable`](../../../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting attributed string key properties

- [`name`](name.md) — The name of the attribute.
