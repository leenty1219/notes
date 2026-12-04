---
title: "ButtonToggleStyle"
path: /documentation/swiftui/buttontogglestyle
url: https://developer.apple.com/documentation/swiftui/buttontogglestyle
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 9.0+"
---

# ButtonToggleStyle

*Structure*

A toggle style that displays as a button with its label as the title.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated struct ButtonToggleStyle
```

## Overview

You can also use [`button`](togglestyle/button.md) to construct this style.

```swift
Toggle(isOn: $isFlagged) {
    Label("Flag", systemImage: "flag.fill")
}
.toggleStyle(.button)
```

## Topics

### Creating the toggle style

- [`init()`](buttontogglestyle/init().md) — Creates a button toggle style.

### Supporting types

- [`makeBody(configuration:)`](buttontogglestyle/makebody(configuration_)~f7928d.md) — Creates a view that represents the body of a toggle button.

## Relationships

### Conforms To

- [`ToggleStyle`](togglestyle.md) — The appearance and behavior of a toggle.

## See Also

### Supporting types

- [`DefaultToggleStyle`](defaulttogglestyle.md) — The default toggle style.
- [`CheckboxToggleStyle`](checkboxtogglestyle.md) — A toggle style that displays a checkbox followed by its label.
- [`SwitchToggleStyle`](switchtogglestyle.md) — A toggle style that displays a leading label and a trailing switch.
