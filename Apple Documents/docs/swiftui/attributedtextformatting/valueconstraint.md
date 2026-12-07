---
title: "AttributedTextFormatting.ValueConstraint"
path: /documentation/swiftui/attributedtextformatting/valueconstraint
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/valueconstraint
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedTextFormatting.ValueConstraint

*Structure*

A text formatting definition that constrains the value of a single attribute to the members of a set.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ValueConstraint<Scope, AttributeKey> where Scope : AttributeScope, AttributeKey : AttributedStringKey, AttributeKey.Value : Sendable
```

## Overview

```swift
struct MyTextFormattingDefinition: AttributedTextFormattingDefinition {
    var body: some AttributedTextFormattingDefinition<
        AttributeScopes.SwiftUIAttributes
    > {
        // Allow no underline or the `.single` underline style. If
        // a text has any other underline style, it is corrected
        // to the default value `.single`
        ValueConstraint(
            for: \.underlineStyle,
            values: [nil, .single],
            default: .single)
    }
}
```

## Topics

### Initializers

- [`init(for:values:default:)`](valueconstraint/init(for_values_default_)~56f471.md) — Create a definition that constrains an attribute’s value to a defined set of allowed values.

## Relationships

### Conforms To

- [`AttributedTextFormattingDefinition`](../attributedtextformattingdefinition.md) — A protocol for defining how text can be styled in a view.
- [`AttributedTextValueConstraint`](../attributedtextvalueconstraint.md) — A protocol for defining a constraint on the value of a certain attribute.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
