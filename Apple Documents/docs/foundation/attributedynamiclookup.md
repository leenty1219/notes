---
title: "AttributeDynamicLookup"
path: /documentation/foundation/attributedynamiclookup
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeDynamicLookup

*Enumeration*

A type to support dynamic member lookup of attributes and containers.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@dynamicMemberLookup @frozen enum AttributeDynamicLookup
```

## Overview

This type allows attribute owners to add extensions that enable dynamic member lookup access to attributes. Supporting types — including [`AttributedString`](attributedstring.md), [`AttributedSubstring`](attributedsubstring.md), and [`AttributeContainer`](attributecontainer.md) — gain dynamic lookup support by extending this type.

You can enable dynamic member lookup for your own [`AttributedStringKey`](attributedstringkey.md) attributes by defining them as implementations, collecting them into an [`AttributeScope`](attributescope.md) and extending [`AttributeDynamicLookup`](attributedynamiclookup.md), like in the following example:

```swift
public extension AttributeDynamicLookup {
    subscript<T: AttributedStringKey>(dynamicMember keyPath: KeyPath<AttributeScopes.MyFrameworkAttributes, T>) -> T {
        return self[T.self]
    }
}
```

## Topics

### Accessing Key Values

- [`subscript(_:)`](attributedynamiclookup/subscript(__)~a99b68.md) — Returns an attributed string key that corresponds to a specified type.

### Accessing Framework Attribute Scopes

- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-3nor6~51414b.md) — Returns the attributed string key for a specified Foundation key path.
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-3neai~8acae7.md) — Returns the attributed string key for a specified Foundation number format key path.
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-3q4ap~324aa2.md) — Returns the attributed string key for a specified SwiftUI key path.
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-4yyyo~84af5d.md) — Returns the attributed string key for a specified UIKit key path.
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-3v1cn~8d633f.md) — Returns the attributed string key for a specified AppKit key path.

### Subscripts

- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-30vmv~b8d086.md)
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-3ft4y~8c63a9.md)
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-4n6dp~0d4db3.md) — Provides dynamic member lookup for translation attributes.
- [`subscript(dynamicMember:)`](attributedynamiclookup/subscript(dynamicmember_)-7vcf2~ed0dce.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.

## See Also

### Using Defined Attributes

- [`AttributeScopes`](attributescopes.md) — Collections of attributes that system frameworks define.
- [`ScopedAttributeContainer`](scopedattributecontainer.md) — An attribute container that allows dynamic member lookup of its contents within the specified attribute scope.
