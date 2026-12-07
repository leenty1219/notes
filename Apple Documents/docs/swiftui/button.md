---
title: "Button"
path: /documentation/swiftui/button
url: https://developer.apple.com/documentation/swiftui/button
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Button

*Structure*

A control that initiates an action.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated struct Button<Label> where Label : View
```

## Mentioned in

- [Building and customizing the menu bar with SwiftUI](building-and-customizing-the-menu-bar-with-swiftui.md)
- [Configuring views](configuring-views.md)
- [Managing search interface activation](managing-search-interface-activation.md)
- [Populating SwiftUI menus with adaptive controls](populating-swiftui-menus-with-adaptive-controls.md)

## Overview

You create a button by providing an action and a label. The action is either a method or closure property that does something when a user clicks or taps the button. The label is a view that describes the button’s action — for example, by showing text, an icon, or both.

The label of a button can be any kind of view, such as a [`Text`](text.md) view for text-only labels:

```swift
Button(action: signIn) {
    Text("Sign In")
}
```

Or a [`Label`](label.md) view, for buttons with both a title and an icon:

```swift
Button(action: signIn) {
    Label("Sign In", systemImage: "arrow.up")
}
```

For those common cases, you can also use the convenience initializers that take a title string or [`LocalizedStringKey`](localizedstringkey.md) as their first parameter, and optionally a system image name or `ImageResource` as their second parameter, instead of a trailing closure:

```swift
Button("Sign In", systemImage: "arrow.up", action: signIn)
```

Prefer to use these convenience initializers, or a [`Label`](label.md) view, when providing both a title and an icon. This allows the button to dynamically adapt its appearance to render its title and icon correctly in containers such as toolbars and menus. For example, on iOS, buttons only display their icons by default when placed in toolbars, but show both a leading title and trailing icon in menus. Defining labels this way also helps with accessibility — for example, applying the [`labelStyle(_:)`](view/labelstyle(__)~cc3bd9.md) modifier with an [`iconOnly`](labelstyle/icononly.md) style to the button will cause it to only visually display its icon, but still use its title to describe the button in accessibility modes like VoiceOver:

```swift
Button("Sign In", systemImage: "arrow.up", action: signIn)
    .labelStyle(.iconOnly)
```

Avoid labels that only use images or exclusively visual components without an accessibility label.

How the user activates the button varies by platform:

- In iOS and watchOS, the user taps the button.
- In macOS, the user clicks the button.
- In tvOS, the user presses “select” on an external remote, like the Siri Remote, while focusing on the button.

The appearance of the button depends on factors like where you place it, whether you assign it a role, and how you style it.

### Adding buttons to containers

Use buttons for any user interface element that initiates an action. Buttons automatically adapt their visual style to match the expected style within these different containers and contexts. For example, to create a [`List`](list.md) cell that initiates an action when selected by the user, add a button to the list’s content:

```swift
List {
    // Cells that show all the current folders.
    ForEach(folders) { folder in
        Text(folder.title)
    }

    // A cell that, when selected, adds a new folder.
    Button(action: addItem) {
        Label("Add Folder", systemImage: "folder.badge.plus")
    }
}
```

![A screenshot of a list of four items. The first three items use a](https://developer.apple.com/images/com.apple.SwiftUI/Button-1@2x.png)

Similarly, to create a context menu item that initiates an action, add a button to the [`contextMenu(_:)`](view/contextmenu(__)~fad306.md) modifier’s content closure:

```swift
.contextMenu {
    Button("Cut", action: cut)
    Button("Copy", action: copy)
    Button("Paste", action: paste)
}
```

![A screenshot of a context menu that contains the three items Cut, Copy,](https://developer.apple.com/images/com.apple.SwiftUI/Button-2@2x.png)

This pattern extends to most other container views in SwiftUI that have customizable, interactive content, like [`Form`](form.md) instances.

### Assigning a role

You can optionally initialize a button with a [`ButtonRole`](buttonrole.md) that characterizes the button’s purpose. For example, you can create a [`destructive`](buttonrole/destructive.md) button for a deletion action:

```swift
 Button("Delete", role: .destructive, action: delete)
```

The system uses the button’s role to style the button appropriately in every context. For example, a destructive button in a contextual menu appears with a red foreground color:

![A screenshot of a context menu that contains the four items Cut, Copy,](https://developer.apple.com/images/com.apple.SwiftUI/Button-3@2x.png)

If you don’t specify a role for a button, the system applies an appropriate default appearance.

### Styling buttons

You can customize a button’s appearance using one of the standard button styles, like [`bordered`](primitivebuttonstyle/bordered.md), and apply the style with the [`buttonStyle(_:)`](view/buttonstyle(__)~f53291.md) modifier:

```swift
HStack {
    Button("Sign In", action: signIn)
    Button("Register", action: register)
}
.buttonStyle(.bordered)
```

If you apply the style to a container view, as in the example above, all the buttons in the container use the style:

![A screenshot of two buttons, side by side, each with a capsule shaped](https://developer.apple.com/images/com.apple.SwiftUI/Button-4@2x.png)

You can also create custom styles. To add a custom appearance with standard interaction behavior, create a style that conforms to the [`ButtonStyle`](buttonstyle.md) protocol. To customize both appearance and interaction behavior, create a style that conforms to the [`PrimitiveButtonStyle`](primitivebuttonstyle.md) protocol. Custom styles can also read the button’s role and use it to adjust the button’s appearance.

## Topics

### Creating a button

- [`init(action:label:)`](button/init(action_label_)~df1f87.md) — Creates a button that displays a custom label.
- [`init(_:action:)`](button/init(__action_)~71ca05.md) — Creates a button that generates its label from a localized string resource.
- [`init(_:image:action:)`](button/init(__image_action_)~cc1ba2.md) — Creates a button that generates its label from a localized string resource and image resource.
- [`init(_:systemImage:action:)`](button/init(__systemimage_action_)~ab1f18.md) — Creates a button that generates its label from a localized string key and system image name.

### Creating a button with a role

- [`init(role:action:label:)`](button/init(role_action_label_)~13bbb8.md) — Creates a button with a specified role that displays a custom label.
- [`init(_:role:action:)`](button/init(__role_action_)~fead76.md) — Creates a button with a specified role that generates its label from a localized string resource.
- [`init(_:image:role:action:)`](button/init(__image_role_action_)~22c58a.md) — Creates a button with a specified role that generates its label from a localized string resource and an image resource.
- [`init(_:systemImage:role:action:)`](button/init(__systemimage_role_action_)~d204d0.md) — Creates a button with a specified role that generates its label from a localized string key and a system image.

### Creating a button from a configuration

- [`init(_:)`](button/init(__)~00a2b9.md) — Creates a button based on a configuration for a style with a custom appearance and custom interaction behavior.

### Creating a button to perform an App Intent

- [`init(_:intent:)`](button/init(__intent_)~4aac8a.md) — Creates a button that performs an `AppIntent` and generates its label from a localized string key.
- [`init(intent:label:)`](button/init(intent_label_)~e0820d.md) — Creates a button that performs an `AppIntent`.
- [`init(_:role:intent:)`](button/init(__role_intent_)~4c6434.md) — Creates a button with a specified role that performs an `AppIntent` and generates its label from a string.
- [`init(role:intent:label:)`](button/init(role_intent_label_)~30a4df.md) — Creates a button with a specified role that performs an `AppIntent`.
- [`init(_:image:role:intent:)`](button/init(__image_role_intent_)~da2014.md) — Creates a button with a specified role that generates its label from a string and an image resource.
- [`init(_:systemImage:role:intent:)`](button/init(__systemimage_role_intent_)~e0ec25.md) — Creates a button with a specified role that generates its label from a string and a system image.

### Initializers

- [`init(role:action:)`](button/init(role_action_)~c310b5.md) — Creates a button that displays a default label.

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Creating buttons

- [`buttonStyle(_:)`](view/buttonstyle(__)~f53291.md) — Sets the style for buttons within this view to a button style with a custom appearance and standard interaction behavior.
- [`buttonBorderShape(_:)`](view/buttonbordershape(__)~afeaba.md) — Sets the border shape for buttons in this view.
- [`ButtonBorderShape`](buttonbordershape.md) — A shape used to draw a button’s border.
- [`buttonRepeatBehavior(_:)`](view/buttonrepeatbehavior(__)~7d9060.md) — Sets whether buttons in this view should repeatedly trigger their actions on prolonged interactions.
- [`ButtonRepeatBehavior`](buttonrepeatbehavior.md) — The options for controlling the repeatability of button actions.
- [`buttonRepeatBehavior`](environmentvalues/buttonrepeatbehavior.md) — Whether buttons with this associated environment should repeatedly trigger their actions on prolonged interactions.
- [`buttonSizing(_:)`](view/buttonsizing(__)~33baa6.md) — The preferred sizing behavior of buttons in the view hierarchy.
- [`ButtonSizing`](buttonsizing.md) — The sizing behavior of `Button`s and other button-like controls.
- [`ButtonRole`](buttonrole.md) — A value that describes the purpose of a button.
