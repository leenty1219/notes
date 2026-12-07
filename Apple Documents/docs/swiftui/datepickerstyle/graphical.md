---
title: "graphical"
path: /documentation/swiftui/datepickerstyle/graphical
url: https://developer.apple.com/documentation/swiftui/datepickerstyle/graphical
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# graphical

*Type Property*

A date picker style that displays an interactive calendar or clock.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor @export(implementation) @preconcurrency static var graphical: GraphicalDatePickerStyle { get }
```

## Discussion

This style is useful when you want to allow browsing through days in a calendar, or when the look of a clock face is appropriate.

## See Also

### Getting built-in date picker styles

- [`automatic`](automatic.md) — The default style for date pickers.
- [`compact`](compact.md) — A date picker style that displays the components in a compact, textual format.
- [`field`](field.md) — A date picker style that displays the components in an editable field.
- [`stepperField`](stepperfield.md) — A system style that displays the components in an editable field, with adjoining stepper that can increment/decrement the selected component.
- [`wheel`](wheel.md) — A date picker style that displays each component as columns in a scrollable wheel.
