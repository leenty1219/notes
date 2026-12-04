---
title: "AttributedTextFormatting.AttributeContainerProxy.Scoped"
path: /documentation/swiftui/attributedtextformatting/attributecontainerproxy/scoped
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/attributecontainerproxy/scoped
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedTextFormatting.AttributeContainerProxy.Scoped

*Structure*

A scoped proxy for a partially validated set of attributes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@dynamicMemberLookup struct Scoped<Subscope> where Subscope : AttributeScope
```

## Overview

Exposes `Attribute` as read-write and all other attributes in the scope as read-only. The type automatically queries the underlying [`AttributedTextFormattingDefinition`](../../attributedtextformattingdefinition.md) to constrain values that are accessed.

> **Note**
>
> This is equivalent to an [`AttributedTextFormatting.AttributeContainerProxy`](../attributecontainerproxy.md), except it only provides dynamic member lookup for attributes in a certain `Subscope`.

## Topics

### Subscripts

- [`subscript(dynamicMember:)`](scoped/subscript(dynamicmember_)~d46c0c.md) — Access the value of the attribute to constrain.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
