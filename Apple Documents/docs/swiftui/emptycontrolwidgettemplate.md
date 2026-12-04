---
title: "EmptyControlWidgetTemplate"
path: /documentation/swiftui/emptycontrolwidgettemplate
url: https://developer.apple.com/documentation/swiftui/emptycontrolwidgettemplate
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# EmptyControlWidgetTemplate

*Structure*

An empty control widget template.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
@MainActor @frozen @preconcurrency struct EmptyControlWidgetTemplate
```

## Topics

### Initializers

- [`init()`](emptycontrolwidgettemplate/init().md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`ControlWidgetTemplate`](controlwidgettemplate.md) — A type that describes a control widget’s content.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.

## See Also

### Composing control widgets

- [`ControlWidget`](controlwidget.md) — The configuration and content of a control widget to display in system spaces such as Control Center, the Lock Screen, and the Action Button.
- [`ControlWidgetConfiguration`](controlwidgetconfiguration.md) — A type that describes a control widget’s content.
- [`EmptyControlWidgetConfiguration`](emptycontrolwidgetconfiguration.md) — An empty control widget configuration.
- [`ControlWidgetConfigurationBuilder`](controlwidgetconfigurationbuilder.md) — A custom attribute that constructs a control widget’s body.
- [`ControlWidgetTemplate`](controlwidgettemplate.md) — A type that describes a control widget’s content.
- [`ControlWidgetTemplateBuilder`](controlwidgettemplatebuilder.md) — A custom attribute that constructs a control widget template’s body.
- [`controlWidgetActionHint(_:)`](view/controlwidgetactionhint(__)~b94622.md) — The action hint of the control described by the modified label.
- [`controlWidgetStatus(_:)`](view/controlwidgetstatus(__)~74f191.md) — The status of the control described by the modified label.
