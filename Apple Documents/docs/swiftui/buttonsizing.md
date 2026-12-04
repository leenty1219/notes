---
title: "ButtonSizing"
path: /documentation/swiftui/buttonsizing
url: https://developer.apple.com/documentation/swiftui/buttonsizing
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# ButtonSizing

*Structure*

The sizing behavior of `Button`s and other button-like controls.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ButtonSizing
```

## Topics

### Type Properties

- [`automatic`](buttonsizing/automatic.md) — The default button sizing behavior appropriate for the button’s contextual placement and platform.
- [`fitted`](buttonsizing/fitted.md) — Sizes a button along its primary axis to fit its inner content, compressing if necessary.
- [`flexible`](buttonsizing/flexible.md) — Sizes a button flexibly along its primary axis, filling its available space by expanding or compressing beyond its ideal size.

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
- [`ButtonRepeatBehavior`](buttonrepeatbehavior.md) — The options for controlling the repeatability of button actions.
- [`buttonRepeatBehavior`](environmentvalues/buttonrepeatbehavior.md) — Whether buttons with this associated environment should repeatedly trigger their actions on prolonged interactions.
- [`buttonSizing(_:)`](view/buttonsizing(__)~33baa6.md) — The preferred sizing behavior of buttons in the view hierarchy.
- [`ButtonRole`](buttonrole.md) — A value that describes the purpose of a button.
