---
title: "CheckboxToggleStyle"
path: /documentation/swiftui/checkboxtogglestyle
url: https://developer.apple.com/documentation/swiftui/checkboxtogglestyle
kind: struct
module: SwiftUI
platforms: "macOS 10.15+"
---

# CheckboxToggleStyle

*Structure*

A toggle style that displays a checkbox followed by its label.

**Availability:** macOS 10.15+

```swift
nonisolated struct CheckboxToggleStyle
```

## Overview

Use the [`checkbox`](togglestyle/checkbox.md) static variable to create this style:

```swift
Toggle("Close windows when quitting an app", isOn: $doesClose)
    .toggleStyle(.checkbox)
```

## Topics

### Creating the toggle style

- [`init()`](checkboxtogglestyle/init().md) — Creates a checkbox toggle style.

### Supporting types

- [`makeBody(configuration:)`](checkboxtogglestyle/makebody(configuration_)~f7928d.md) — Creates a view that represents the body of a toggle checkbox.

## Relationships

### Conforms To

- [`ToggleStyle`](togglestyle.md) — The appearance and behavior of a toggle.

## See Also

### Supporting types

- [`DefaultToggleStyle`](defaulttogglestyle.md) — The default toggle style.
- [`ButtonToggleStyle`](buttontogglestyle.md) — A toggle style that displays as a button with its label as the title.
- [`SwitchToggleStyle`](switchtogglestyle.md) — A toggle style that displays a leading label and a trailing switch.
