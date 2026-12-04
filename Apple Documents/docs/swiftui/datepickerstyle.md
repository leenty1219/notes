---
title: "DatePickerStyle"
path: /documentation/swiftui/datepickerstyle
url: https://developer.apple.com/documentation/swiftui/datepickerstyle
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# DatePickerStyle

*Protocol*

A type that specifies the appearance and interaction of all date pickers within a view hierarchy.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
@MainActor @preconcurrency protocol DatePickerStyle
```

## Overview

To configure the current date picker style for a view hierarchy, use the [`datePickerStyle(_:)`](view/datepickerstyle(__)~f352c6.md) modifier.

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

### Getting built-in date picker styles

- [`automatic`](datepickerstyle/automatic.md) — The default style for date pickers.
- [`compact`](datepickerstyle/compact.md) — A date picker style that displays the components in a compact, textual format.
- [`field`](datepickerstyle/field.md) — A date picker style that displays the components in an editable field.
- [`graphical`](datepickerstyle/graphical.md) — A date picker style that displays an interactive calendar or clock.
- [`stepperField`](datepickerstyle/stepperfield.md) — A system style that displays the components in an editable field, with adjoining stepper that can increment/decrement the selected component.
- [`wheel`](datepickerstyle/wheel.md) — A date picker style that displays each component as columns in a scrollable wheel.

### Creating custom date picker styles

- [`makeBody(configuration:)`](datepickerstyle/makebody(configuration_)~f7928d.md) — Returns the appearance and interaction content for a `DatePicker`.
- [`DatePickerStyleConfiguration`](datepickerstyleconfiguration.md) — The properties of a `DatePicker`.
- [`DatePickerStyle.Configuration`](datepickerstyle/configuration.md) — A type alias for the properties of a `DatePicker`.
- [`Body`](datepickerstyle/body.md) — A view representing the appearance and interaction of a `DatePicker`.

### Supporting types

- [`DefaultDatePickerStyle`](defaultdatepickerstyle.md) — The default style for date pickers.
- [`CompactDatePickerStyle`](compactdatepickerstyle.md) — A date picker style that displays the components in a compact, textual format.
- [`FieldDatePickerStyle`](fielddatepickerstyle.md) — A date picker style that displays the components in an editable field.
- [`GraphicalDatePickerStyle`](graphicaldatepickerstyle.md) — A date picker style that displays an interactive calendar or clock.
- [`StepperFieldDatePickerStyle`](stepperfielddatepickerstyle.md) — A system style that displays the components in an editable field, with adjoining stepper that can increment/decrement the selected component.
- [`WheelDatePickerStyle`](wheeldatepickerstyle.md) — A date picker style that displays each component as columns in a scrollable wheel.

## Relationships

### Conforming Types

- [`CompactDatePickerStyle`](compactdatepickerstyle.md) — A date picker style that displays the components in a compact, textual format.
- [`DefaultDatePickerStyle`](defaultdatepickerstyle.md) — The default style for date pickers.
- [`FieldDatePickerStyle`](fielddatepickerstyle.md) — A date picker style that displays the components in an editable field.
- [`GraphicalDatePickerStyle`](graphicaldatepickerstyle.md) — A date picker style that displays an interactive calendar or clock.
- [`StepperFieldDatePickerStyle`](stepperfielddatepickerstyle.md) — A system style that displays the components in an editable field, with adjoining stepper that can increment/decrement the selected component.
- [`WheelDatePickerStyle`](wheeldatepickerstyle.md) — A date picker style that displays each component as columns in a scrollable wheel.

## See Also

### Styling pickers

- [`pickerStyle(_:)`](view/pickerstyle(__)~1fa73d.md) — Sets the style for pickers within this view.
- [`PickerStyle`](pickerstyle.md) — A type that specifies the appearance and interaction of all pickers within a view hierarchy.
- [`datePickerStyle(_:)`](view/datepickerstyle(__)~f352c6.md) — Sets the style for date pickers within this view.
