---
title: "FormStyle"
path: /documentation/swiftui/formstyle
url: https://developer.apple.com/documentation/swiftui/formstyle
kind: protocol
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# FormStyle

*Protocol*

The appearance and behavior of a form.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@MainActor @preconcurrency protocol FormStyle
```

## Overview

To configure the style for a single [`Form`](form.md) or for all form instances in a view hierarchy, use the [`formStyle(_:)`](view/formstyle(__)~150eaa.md) modifier.

A type conforming to this protocol inherits `@preconcurrency @MainActor` isolation from the protocol if the conformance is included in the type’s base declaration:

```swift
struct MyCustomType: Transition {
    // `@preconcurrency @MainActor` isolation by default
}
```

Isolation to the main actor is the default, but it’s not required. Declare the conformance in an extension to opt out of main actor isolation:

```swift
extension MyCustomType: Transition {
    // `nonisolated` by default
}
```

## Topics

### Getting built-in form styles

- [`automatic`](formstyle/automatic.md) — The default form style.
- [`columns`](formstyle/columns.md) — A non-scrolling form style with a trailing aligned column of labels next to a leading aligned column of values.
- [`grouped`](formstyle/grouped.md) — A form style with grouped rows.

### Creating custom form styles

- [`makeBody(configuration:)`](formstyle/makebody(configuration_)~f7928d.md) — Creates a view that represents the body of a form.
- [`FormStyle.Configuration`](formstyle/configuration.md) — The properties of a form instance.
- [`Body`](formstyle/body.md) — A view that represents the appearance and interaction of a form.

### Supporting types

- [`AutomaticFormStyle`](automaticformstyle.md) — The default form style.
- [`ColumnsFormStyle`](columnsformstyle.md) — A non-scrolling form style with a trailing aligned column of labels next to a leading aligned column of values.
- [`GroupedFormStyle`](groupedformstyle.md) — A form style with grouped rows.

## Relationships

### Conforming Types

- [`AutomaticFormStyle`](automaticformstyle.md) — The default form style.
- [`ColumnsFormStyle`](columnsformstyle.md) — A non-scrolling form style with a trailing aligned column of labels next to a leading aligned column of values.
- [`GroupedFormStyle`](groupedformstyle.md) — A form style with grouped rows.

## See Also

### Styling groups

- [`controlGroupStyle(_:)`](view/controlgroupstyle(__)~2e8f5e.md) — Sets the style for control groups within this view.
- [`ControlGroupStyle`](controlgroupstyle.md) — Defines the implementation of all control groups within a view hierarchy.
- [`ControlGroupStyleConfiguration`](controlgroupstyleconfiguration.md) — The properties of a control group.
- [`formStyle(_:)`](view/formstyle(__)~150eaa.md) — Sets the style for forms in a view hierarchy.
- [`FormStyleConfiguration`](formstyleconfiguration.md) — The properties of a form instance.
- [`groupBoxStyle(_:)`](view/groupboxstyle(__)~152044.md) — Sets the style for group boxes within this view.
- [`GroupBoxStyle`](groupboxstyle.md) — A type that specifies the appearance and interaction of all group boxes within a view hierarchy.
- [`GroupBoxStyleConfiguration`](groupboxstyleconfiguration.md) — The properties of a group box instance.
- [`indexViewStyle(_:)`](view/indexviewstyle(__)~716a87.md) — Sets the style for the index view within the current environment.
- [`IndexViewStyle`](indexviewstyle.md) — Defines the implementation of all `IndexView` instances within a view hierarchy.
- [`labeledContentStyle(_:)`](view/labeledcontentstyle(__)~f85547.md) — Sets a style for labeled content.
- [`LabeledContentStyle`](labeledcontentstyle.md) — The appearance and behavior of a labeled content instance..
- [`LabeledContentStyleConfiguration`](labeledcontentstyleconfiguration.md) — The properties of a labeled content instance.
