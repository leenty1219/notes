---
title: "EncodableWithConfiguration"
path: /documentation/foundation/encodablewithconfiguration
url: https://developer.apple.com/documentation/foundation/encodablewithconfiguration
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# EncodableWithConfiguration

*Protocol*

A protocol for types that support encoding when supplied with an additional configuration type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol EncodableWithConfiguration
```

## Topics

### Encoding

- [`encode(to:configuration:)`](encodablewithconfiguration/encode(to_configuration_)~da32dc.md) — Encodes the value into the specified encoder with help from the provided configuration.

### Supporting Types

- [`EncodingConfiguration`](encodablewithconfiguration/encodingconfiguration.md) — The type of the encoding configuration.

## Relationships

### Conforming Types

- [`AttributeContainer`](attributecontainer.md) — A container for attribute keys and values.
- [`AttributedString`](attributedstring.md) — A value type for a string with associated attributes for portions of its text.
- [`Expression`](expression.md)
- [`Predicate`](predicate.md) — A logical condition used to test a set of input values for searching or filtering.

## See Also

### Serializing Arbitrary Payloads

- [`CodableWithConfiguration`](codablewithconfiguration.md) — A type that can convert itself into and out of an external representation with the help of a configuration that handles encoding contained types.
- [`CodableConfiguration`](codableconfiguration.md) — A property wrapper that makes a type codable, by supplying a configuration that provides additional information for serialization.
- [`DecodableWithConfiguration`](decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`DecodingConfigurationProviding`](decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
