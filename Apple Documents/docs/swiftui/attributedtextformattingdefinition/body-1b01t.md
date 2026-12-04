---
title: "body"
path: /documentation/swiftui/attributedtextformattingdefinition/body-1b01t
url: https://developer.apple.com/documentation/swiftui/attributedtextformattingdefinition/body-1b01t
kind: property
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# body

*Instance Property*

The constraints of the formatting definition.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@AttributedTextFormatting.DefinitionBuilder<Self.Scope> var body: Self.Body { get }
```

## Discussion

When you implement a custom definition, you must implement a computed `body` property to provide the constraints of your definition. Return a definition that’s composed of built-in definitions that SwiftUI provides, such as [`AttributedTextFormattingDefinition.ValueConstraint`](valueconstraint.md) and [`AttributedTextValueConstraint`](../attributedtextvalueconstraint.md)s, plus other composite [`AttributedTextFormattingDefinition`](../attributedtextformattingdefinition.md)s that you’ve already defined:

```swift
struct MyTextFormattingDefinition: AttributedTextFormattingDefinition {
    var body: some AttributedTextFormattingDefinition<
        AttributeScopes.SwiftUIAttributes
    > {
        ValueConstraint(
            for: \.underlineStyle,
            values: [nil, .single],
            default: .single)
        MyAttributedTextValueConstraint()
    }
}
```

Note that the order of the constraints in the result builder matters as constraints are applied in order. For details, see `AttributedTextValueConstraint/constrain(_:)-(Attributes)`.

## Default Implementations

### AttributedTextFormattingDefinition Implementations

- [`body`](body-48m9l.md)
