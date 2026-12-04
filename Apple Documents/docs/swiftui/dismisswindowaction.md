---
title: "DismissWindowAction"
path: /documentation/swiftui/dismisswindowaction
url: https://developer.apple.com/documentation/swiftui/dismisswindowaction
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# DismissWindowAction

*Structure*

An action that dismisses a window associated to a particular scene.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency struct DismissWindowAction
```

## Overview

Use the [`dismissWindow`](environmentvalues/dismisswindow.md) environment value to get the instance of this structure for a given [`Environment`](environment.md). Then call the instance to dismiss a window. You call the instance directly because it defines a [`callAsFunction(id:)`](dismisswindowaction/callasfunction(id_)~8f5656.md) method that Swift calls when you call the instance.

For example, you can define a button that closes an auxiliary window:

```swift
@main
struct MyApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
        #if os(macOS)
        Window("Auxiliary", id: "auxiliary") {
            AuxiliaryContentView()
        }
        #endif
    }
}

struct DismissWindowButton: View {
    @Environment(\.dismissWindow) private var dismissWindow

    var body: some View {
        Button("Close Auxiliary Window") {
            dismissWindow(id: "auxiliary")
        }
    }
}
```

If the window was opened with [`pushWindow`](environmentvalues/pushwindow.md), the original presenting will reappear when this action is performed.

## Topics

### Calling the action

- [`callAsFunction()`](dismisswindowaction/callasfunction().md) — Dismisses the current window.
- [`callAsFunction(id:)`](dismisswindowaction/callasfunction(id_)~8f5656.md) — Dismisses the window that’s associated with the specified identifier.
- [`callAsFunction(id:value:)`](dismisswindowaction/callasfunction(id_value_)~1aed29.md) — Dismisses the window defined by the window group that is presenting the specified value type and that’s associated with the specified identifier.
- [`callAsFunction(value:)`](dismisswindowaction/callasfunction(value_)~7ce039.md) — Dismisses the window defined by the window group that is presenting the specified value type.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Closing windows

- [`dismissWindow`](environmentvalues/dismisswindow.md) — A window dismissal action stored in a view’s environment.
- [`dismiss`](environmentvalues/dismiss.md) — An action that dismisses the current presentation.
- [`DismissAction`](dismissaction.md) — An action that dismisses a presentation.
- [`DismissBehavior`](dismissbehavior.md) — Programmatic window dismissal behaviors.
