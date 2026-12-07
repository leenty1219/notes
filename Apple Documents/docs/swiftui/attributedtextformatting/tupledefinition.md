---
title: "AttributedTextFormatting.TupleDefinition"
path: /documentation/swiftui/attributedtextformatting/tupledefinition
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/tupledefinition
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedTextFormatting.TupleDefinition

*Structure*

A text formatting definition that enforces the constraints of a series of text formatting definitions.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct TupleDefinition<Scope, each Definition> where Scope : AttributeScope, repeat each Definition : AttributedTextFormattingDefinition
```

## Overview

> **Note**
>
> All sub-definitions are required to have the same `Scope`.

## Topics

### Initializers

- [`init(definition:)`](tupledefinition/init(definition_)~7471cb.md)

## Relationships

### Conforms To

- [`AttributedTextFormattingDefinition`](../attributedtextformattingdefinition.md) — A protocol for defining how text can be styled in a view.
