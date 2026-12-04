---
title: "compact"
path: /documentation/swiftui/datepickerstyle/compact
url: https://developer.apple.com/documentation/swiftui/datepickerstyle/compact
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 13.4+, macOS 10.15.4+, visionOS 1.0+"
---

# compact

*Type Property*

A date picker style that displays the components in a compact, textual format.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 13.4+, macOS 10.15.4+, visionOS 1.0+

```swift
@MainActor @export(implementation) @preconcurrency static var compact: CompactDatePickerStyle { get }
```

## Discussion

Use this style when space is constrained and users expect to make specific date and time selections. Some variants may include rich editing controls in a pop up.

## See Also

### Getting built-in date picker styles

- [`automatic`](automatic.md) — The default style for date pickers.
- [`field`](field.md) — A date picker style that displays the components in an editable field.
- [`graphical`](graphical.md) — A date picker style that displays an interactive calendar or clock.
- [`stepperField`](stepperfield.md) — A system style that displays the components in an editable field, with adjoining stepper that can increment/decrement the selected component.
- [`wheel`](wheel.md) — A date picker style that displays each component as columns in a scrollable wheel.
