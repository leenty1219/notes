---
title: "ColumnsFormStyle"
path: /documentation/swiftui/columnsformstyle
url: https://developer.apple.com/documentation/swiftui/columnsformstyle
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ColumnsFormStyle

*Structure*

A non-scrolling form style with a trailing aligned column of labels next to a leading aligned column of values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated struct ColumnsFormStyle
```

## Overview

Use the [`columns`](formstyle/columns.md) static variable to create this style:

```swift
Form {
   ...
}
.formStyle(.columns)
```

## Topics

### Creating the form style

- [`init()`](columnsformstyle/init().md) — A non-scrolling form style with a trailing aligned column of labels next to a leading aligned column of values.

## Relationships

### Conforms To

- [`FormStyle`](formstyle.md) — The appearance and behavior of a form.

## See Also

### Supporting types

- [`AutomaticFormStyle`](automaticformstyle.md) — The default form style.
- [`GroupedFormStyle`](groupedformstyle.md) — A form style with grouped rows.
