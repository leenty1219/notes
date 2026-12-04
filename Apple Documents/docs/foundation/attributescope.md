---
title: "AttributeScope"
path: /documentation/foundation/attributescope
url: https://developer.apple.com/documentation/foundation/attributescope
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScope

*Protocol*

A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol AttributeScope : DecodingConfigurationProviding, EncodingConfigurationProviding, SendableMetatype
```

## Overview

Attribute owners — typically frameworks — define attributes with [`AttributedStringKey`](attributedstringkey.md) types. To allow access to attributes with dynamic member lookup, owners create one or more structures that conform to [`AttributeScope`](attributescope.md). The scopes provide short names for their attributes that map to the [`AttributedStringKey`](attributedstringkey.md) type. The following example shows how to do this:

```swift
struct TextStyleAttributes : AttributeScope {
    let foregroundColor : ForegroundColorAttribute // ForegroundColorAttribute.Value == Color
    let backgroundColor : BackgroundColorAttribute // BackgroundColorAttribute.Value == Color
    let underlineStyle : UnderlineStyleAttribute // UnderlineStyleAttribute.Value == UnderlineStyle
    // etc.
}
```

This allows callers to use a syntax like `myAttributedString.foregroundColor = .red`.

## Topics

### Supporting Coding Configurations

- [`encodingConfiguration`](attributescope/encodingconfiguration.md) — The configuration for encoding the attribute scope.
- [`decodingConfiguration`](attributescope/decodingconfiguration.md) — The configuration for decoding the attribute scope.

### Type Properties

- [`attributeKeys`](attributescope/attributekeys.md) — A list of all attribute keys contained within this scope and any sub-scopes.

## Relationships

### Inherits From

- [`DecodingConfigurationProviding`](decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`AttributeScopes.AccessibilityAttributes`](attributescopes/accessibilityattributes.md)
- [`AttributeScopes.AppKitAttributes`](attributescopes/appkitattributes.md) — Attribute scopes that AppKit defines.
- [`AttributeScopes.FoundationAttributes`](attributescopes/foundationattributes.md) — Attribute scopes that Foundation defines.
- [`AttributeScopes.FoundationAttributes.NumberFormatAttributes`](attributescopes/foundationattributes/numberformatattributes.md) — A type for using a number format as an attribute.
- [`AttributeScopes.SpeechAttributes`](attributescopes/speechattributes.md)
- [`AttributeScopes.SwiftUIAttributes`](attributescopes/swiftuiattributes.md) — Attribute scopes that SwiftUI defines.
- [`AttributeScopes.TranslationAttributes`](attributescopes/translationattributes.md) — A scope that defines translation-specific properties on attributed strings.
- [`AttributeScopes.UIKitAttributes`](attributescopes/uikitattributes.md) — Attribute scopes that UIKit defines.
