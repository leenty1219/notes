---
title: "ButtonRepeatBehavior"
path: /documentation/swiftui/buttonrepeatbehavior
url: https://developer.apple.com/documentation/swiftui/buttonrepeatbehavior
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# ButtonRepeatBehavior

*Structure*

The options for controlling the repeatability of button actions.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct ButtonRepeatBehavior
```

## Overview

Use values of this type with the [`buttonRepeatBehavior(_:)`](view/buttonrepeatbehavior(__)~7d9060.md) modifier.

## Topics

### Getting repeat behaviors

- [`automatic`](buttonrepeatbehavior/automatic.md) — The automatic repeat behavior.
- [`enabled`](buttonrepeatbehavior/enabled.md) — Repeating button actions will be enabled.
- [`disabled`](buttonrepeatbehavior/disabled.md) — Repeating button actions will be disabled.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating buttons

- [`Button`](button.md) — A control that initiates an action.
- [`buttonStyle(_:)`](view/buttonstyle(__)~f53291.md) — Sets the style for buttons within this view to a button style with a custom appearance and standard interaction behavior.
- [`buttonBorderShape(_:)`](view/buttonbordershape(__)~afeaba.md) — Sets the border shape for buttons in this view.
- [`ButtonBorderShape`](buttonbordershape.md) — A shape used to draw a button’s border.
- [`buttonRepeatBehavior(_:)`](view/buttonrepeatbehavior(__)~7d9060.md) — Sets whether buttons in this view should repeatedly trigger their actions on prolonged interactions.
- [`buttonRepeatBehavior`](environmentvalues/buttonrepeatbehavior.md) — Whether buttons with this associated environment should repeatedly trigger their actions on prolonged interactions.
- [`buttonSizing(_:)`](view/buttonsizing(__)~33baa6.md) — The preferred sizing behavior of buttons in the view hierarchy.
- [`ButtonSizing`](buttonsizing.md) — The sizing behavior of `Button`s and other button-like controls.
- [`ButtonRole`](buttonrole.md) — A value that describes the purpose of a button.
