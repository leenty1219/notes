---
title: "AttributedTextFormatting.AttributeContainerProxy"
path: /documentation/swiftui/attributedtextformatting/attributecontainerproxy
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/attributecontainerproxy
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedTextFormatting.AttributeContainerProxy

*Structure*

A proxy for a partially validated set of attributes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@dynamicMemberLookup struct AttributeContainerProxy<Scope, Attribute> where Scope : AttributeScope, Attribute : AttributedStringKey, Attribute.Value : Sendable
```

## Overview

Exposes `Attribute` as read-write and all other attributes as read-only. The type automatically queries the underlying [`AttributedTextFormattingDefinition`](../attributedtextformattingdefinition.md) to constrain values that are accessed.

## Topics

### Structures

- [`AttributedTextFormatting.AttributeContainerProxy.Scoped`](attributecontainerproxy/scoped.md) — A scoped proxy for a partially validated set of attributes.

### Subscripts

- [`subscript(_:)`](attributecontainerproxy/subscript(__)~a99b68.md) — Access the value of the attribute to constrain.
- [`subscript(dynamicMember:)`](attributecontainerproxy/subscript(dynamicmember_)~d46c0c.md) — Access the value of the attribute to constrain.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
