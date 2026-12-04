---
title: "DefaultButtonStyle"
path: /documentation/swiftui/defaultbuttonstyle
url: https://developer.apple.com/documentation/swiftui/defaultbuttonstyle
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# DefaultButtonStyle

*Structure*

The default button style, based on the button’s context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated struct DefaultButtonStyle
```

## Overview

You can also use [`automatic`](primitivebuttonstyle/automatic.md) to construct this style.

## Topics

### Creating the button style

- [`init()`](defaultbuttonstyle/init().md) — Creates a default button style.

### Supporting types

- [`makeBody(configuration:)`](defaultbuttonstyle/makebody(configuration_)~f7928d.md) — Creates a view that represents the body of a button.

## Relationships

### Conforms To

- [`PrimitiveButtonStyle`](primitivebuttonstyle.md) — A type that applies custom interaction behavior and a custom appearance to all buttons within a view hierarchy.

## See Also

### Supporting types

- [`AccessoryBarButtonStyle`](accessorybarbuttonstyle.md) — A button style that you use for actions in an accessory toolbar that narrow the focus of a search or other operation.
- [`AccessoryBarActionButtonStyle`](accessorybaractionbuttonstyle.md) — A button style that you use for extra actions in an accessory toolbar.
- [`BorderedButtonStyle`](borderedbuttonstyle.md) — A button style that applies standard border artwork based on the button’s context.
- [`BorderedProminentButtonStyle`](borderedprominentbuttonstyle.md) — A button style that applies standard border prominent artwork based on the button’s context.
- [`BorderlessButtonStyle`](borderlessbuttonstyle.md) — A button style that doesn’t apply a border.
- [`CardButtonStyle`](cardbuttonstyle.md) — A button style that doesn’t pad the content, and applies a motion effect when a button has focus.
- [`LinkButtonStyle`](linkbuttonstyle.md) — A button style for buttons that emulate links.
- [`PlainButtonStyle`](plainbuttonstyle.md) — A button style that doesn’t style or decorate its content while idle, but may apply a visual effect to indicate the pressed, focused, or enabled state of the button.
