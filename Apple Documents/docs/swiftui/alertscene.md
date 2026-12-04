---
title: "AlertScene"
path: /documentation/swiftui/alertscene
url: https://developer.apple.com/documentation/swiftui/alertscene
kind: struct
module: SwiftUI
platforms: "macOS 15.0+"
---

# AlertScene

*Structure*

A scene that renders itself as a standalone alert dialog.

**Availability:** macOS 15.0+

```swift
nonisolated struct AlertScene<Actions, Message> where Actions : View, Message : View
```

## Overview

Alert scenes present themselves in the center of the current display, and don’t attach to any particular window. The system prevents interaction with the app until someone dismisses the alert scene.

```swift
@main
struct MyApp: App {
    @State private var showLoginAlert = true
    @State private var loggedIn = false

    var body: some Scene {
        Window("Welcome User Window", id:"WelcomeWindow") {
            ...
        }
        .defaultLaunchBehavior(loggedIn ? .presented : .suppressed)

        AlertScene("Login Required", isPresented: $showLoginAlert) {
            Button("OK") {
                ...
            }
        }
    }
}
```

All the actions you provide in the [`ContentBuilder`](contentbuilder.md) dismiss the alert when someone invokes them. Like the alert modifier, specify the role of the buttons with [`cancel`](buttonrole/cancel.md) or [`destructive`](buttonrole/destructive.md). If you don’t provide any actions, the system automatically includes a button with the title “OK” that dismisses the alert scene.

## Topics

### Initializers

- [`init(_:isPresented:actions:)`](alertscene/init(__ispresented_actions_)~9861c4.md) — Creates an alert scene with a title and a set of actions. Note that this creates a text view on your behalf.
- [`init(_:isPresented:actions:message:)`](alertscene/init(__ispresented_actions_message_)~d05aab.md) — Creates an alert scene with a title, a set of actions, and a message. Note that this creates a text view on your behalf.
- [`init(_:isPresented:presenting:actions:)`](alertscene/init(__ispresented_presenting_actions_)~4f8eb5.md) — Creates an alert scene, using the given data to produce the alert’s content with a title, and a set of actions. Note that this creates a text view on your behalf.
- [`init(_:isPresented:presenting:actions:message:)`](alertscene/init(__ispresented_presenting_actions_message_)~e5e072.md) — Creates an alert scene, using the given data to produce the alert’s content with a title, a set of actions, and a message. Note that this creates a text view on your behalf.
- [`init(_:item:actions:)`](alertscene/init(__item_actions_)~1bac3f.md) — Creates an alert scene, using the given data to produce the alert’s content with a title, and a set of actions. Note that this creates a text view on your behalf.
- [`init(_:item:actions:message:)`](alertscene/init(__item_actions_message_)~53b2c3.md) — Creates an alert scene, using the given data to produce the alert’s content with a title, a set of actions, and a message. Note that this creates a text view on your behalf.

## Relationships

### Conforms To

- [`Scene`](scene.md) — A part of an app’s user interface with a life cycle managed by the system.

## See Also

### Presenting an alert

- [`alert(_:isPresented:actions:)`](view/alert(__ispresented_actions_)~3ab1f2.md) — Presents an alert when a given condition is true, using a localized string resource for the title.
- [`alert(_:isPresented:presenting:actions:)`](view/alert(__ispresented_presenting_actions_)~9e6478.md) — Presents an alert using the given data to produce the alert’s content and a localized string resource for a title.
- [`alert(_:item:actions:)`](view/alert(__item_actions_)~084662.md) — Presents an alert using the given data to produce the alert’s content and a text view as a title.
- [`alert(error:actions:)`](view/alert(error_actions_)~4dbc8e.md) — Presents an alert when an error is present.
- [`alert(isPresented:error:actions:)`](view/alert(ispresented_error_actions_)~511444.md) — Presents an alert when an error is present.
- [`alert(_:isPresented:actions:message:)`](view/alert(__ispresented_actions_message_)~7a2ed5.md) — Presents an alert with a message when a given condition is true, using a localized string resource for a title.
- [`alert(_:isPresented:presenting:actions:message:)`](view/alert(__ispresented_presenting_actions_message_)~117b7a.md) — Presents an alert with a message using the given data to produce the alert’s content and a localized string resource for a title.
- [`alert(_:item:actions:message:)`](view/alert(__item_actions_message_)~79a9c4.md) — Presents an alert with a message using the given data to produce the alert’s content and a localized string key for a title.
- [`alert(error:actions:message:)`](view/alert(error_actions_message_)~657282.md) — Presents an alert with a message when an error is present.
- [`alert(isPresented:error:actions:message:)`](view/alert(ispresented_error_actions_message_)~743398.md) — Presents an alert with a message when an error is present.
