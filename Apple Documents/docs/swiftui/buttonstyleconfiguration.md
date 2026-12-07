---
title: "ButtonStyleConfiguration"
path: /documentation/swiftui/buttonstyleconfiguration
url: https://developer.apple.com/documentation/swiftui/buttonstyleconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ButtonStyleConfiguration

*Structure*

The properties of a button.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ButtonStyleConfiguration
```

## Topics

### Configuring a button’s label

- [`label`](buttonstyleconfiguration/label-swift.property.md) — A view that describes the effect of pressing the button.
- [`ButtonStyleConfiguration.Label`](buttonstyleconfiguration/label-swift.struct.md) — A type-erased label of a button.

### Configuring a button’s interaction state

- [`isPressed`](buttonstyleconfiguration/ispressed.md) — A Boolean that indicates whether the user is currently pressing the button.

### Defining the button’s purpose

- [`role`](buttonstyleconfiguration/role.md) — An optional semantic role that describes the button’s purpose.

## See Also

### Styling buttons

- [`buttonStyle(_:)`](view/buttonstyle(__)~f53291.md) — Sets the style for buttons within this view to a button style with a custom appearance and standard interaction behavior.
- [`ButtonStyle`](buttonstyle.md) — A type that applies standard interaction behavior and a custom appearance to all buttons within a view hierarchy.
- [`PrimitiveButtonStyle`](primitivebuttonstyle.md) — A type that applies custom interaction behavior and a custom appearance to all buttons within a view hierarchy.
- [`PrimitiveButtonStyleConfiguration`](primitivebuttonstyleconfiguration.md) — The properties of a button.
- [`signInWithAppleButtonStyle(_:)`](view/signinwithapplebuttonstyle(__)~57da6e.md) — Sets the style used for displaying the control (see `SignInWithAppleButton.Style`).
- [`buttonSizing(_:)`](view/buttonsizing(__)~33baa6.md) — The preferred sizing behavior of buttons in the view hierarchy.
- [`ButtonSizing`](buttonsizing.md) — The sizing behavior of `Button`s and other button-like controls.
