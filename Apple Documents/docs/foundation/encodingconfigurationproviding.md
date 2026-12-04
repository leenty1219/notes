---
title: "EncodingConfigurationProviding"
path: /documentation/foundation/encodingconfigurationproviding
url: https://developer.apple.com/documentation/foundation/encodingconfigurationproviding
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# EncodingConfigurationProviding

*Protocol*

A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol EncodingConfigurationProviding
```

## Topics

### Accessing the Configuration

- [`encodingConfiguration`](encodingconfigurationproviding/encodingconfiguration-swift.type.property.md) — The configuration instance that assists in encoding another type.

### Supporting Types

- [`EncodingConfiguration`](encodingconfigurationproviding/encodingconfiguration-swift.associatedtype.md)

## Relationships

### Inherited By

- [`AttributeScope`](attributescope.md) — A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.

### Conforming Types

- [`AttributeScopes.AccessibilityAttributes`](attributescopes/accessibilityattributes.md)
- [`AttributeScopes.AppKitAttributes`](attributescopes/appkitattributes.md) — Attribute scopes that AppKit defines.
- [`AttributeScopes.FoundationAttributes`](attributescopes/foundationattributes.md) — Attribute scopes that Foundation defines.
- [`AttributeScopes.FoundationAttributes.NumberFormatAttributes`](attributescopes/foundationattributes/numberformatattributes.md) — A type for using a number format as an attribute.
- [`AttributeScopes.SpeechAttributes`](attributescopes/speechattributes.md)
- [`AttributeScopes.SwiftUIAttributes`](attributescopes/swiftuiattributes.md) — Attribute scopes that SwiftUI defines.
- [`AttributeScopes.TranslationAttributes`](attributescopes/translationattributes.md) — A scope that defines translation-specific properties on attributed strings.
- [`AttributeScopes.UIKitAttributes`](attributescopes/uikitattributes.md) — Attribute scopes that UIKit defines.

## See Also

### Serializing Arbitrary Payloads

- [`CodableWithConfiguration`](codablewithconfiguration.md) — A type that can convert itself into and out of an external representation with the help of a configuration that handles encoding contained types.
- [`CodableConfiguration`](codableconfiguration.md) — A property wrapper that makes a type codable, by supplying a configuration that provides additional information for serialization.
- [`DecodableWithConfiguration`](decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`DecodingConfigurationProviding`](decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodableWithConfiguration`](encodablewithconfiguration.md) — A protocol for types that support encoding when supplied with an additional configuration type.
