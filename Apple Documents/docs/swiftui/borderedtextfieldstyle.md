---
title: "BorderedTextFieldStyle"
path: /documentation/swiftui/borderedtextfieldstyle
url: https://developer.apple.com/documentation/swiftui/borderedtextfieldstyle
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# BorderedTextFieldStyle

*Structure*

A text field style with a system-defined border.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct BorderedTextFieldStyle
```

## Overview

The shape of the border is determined by the [`textInputBorderShape(_:)`](view/textinputbordershape(__)~55c50c.md) modifier.

You can also use [`bordered`](textfieldstyle/bordered.md) to construct this style.

## Topics

### Initializers

- [`init()`](borderedtextfieldstyle/init().md)

## Relationships

### Conforms To

- [`TextFieldStyle`](textfieldstyle.md) — A specification for the appearance and interaction of a text field.

## See Also

### Supporting types

- [`DefaultTextFieldStyle`](defaulttextfieldstyle.md) — The default text field style, based on the text field’s context.
- [`PlainTextFieldStyle`](plaintextfieldstyle.md) — A text field style with no decoration.
