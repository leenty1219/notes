---
title: "stepperField"
path: /documentation/swiftui/datepickerstyle/stepperfield
url: https://developer.apple.com/documentation/swiftui/datepickerstyle/stepperfield
kind: property
module: SwiftUI
platforms: "macOS 10.15+"
---

# stepperField

*Type Property*

A system style that displays the components in an editable field, with adjoining stepper that can increment/decrement the selected component.

**Availability:** macOS 10.15+

```swift
@MainActor @export(implementation) @preconcurrency static var stepperField: StepperFieldDatePickerStyle { get }
```

## Discussion

This style is useful when space is constrained and users expect to make specific date and time selections.

## See Also

### Getting built-in date picker styles

- [`automatic`](automatic.md) — The default style for date pickers.
- [`compact`](compact.md) — A date picker style that displays the components in a compact, textual format.
- [`field`](field.md) — A date picker style that displays the components in an editable field.
- [`graphical`](graphical.md) — A date picker style that displays an interactive calendar or clock.
- [`wheel`](wheel.md) — A date picker style that displays each component as columns in a scrollable wheel.
