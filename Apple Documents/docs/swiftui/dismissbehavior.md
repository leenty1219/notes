---
title: "DismissBehavior"
path: /documentation/swiftui/dismissbehavior
url: https://developer.apple.com/documentation/swiftui/dismissbehavior
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# DismissBehavior

*Structure*

Programmatic window dismissal behaviors.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct DismissBehavior
```

## Overview

Use values of this type to control window dismissal during the current transaction.

For example, to dismiss windows showing a modal presentation that would otherwise prohibit dismissal, use the [`destructive`](dismissbehavior/destructive.md) behavior:

```swift
struct DismissWindowButton: View {
    @Environment(\.dismissWindow) private var dismissWindow

    var body: some View {
        Button("Close Auxiliary Window") {
            withTransaction(\.dismissBehavior, .destructive) {
                dismissWindow(id: "auxiliary")
            }
        }
    }
}
```

## Topics

### Getting behaviors

- [`destructive`](dismissbehavior/destructive.md) — The destructive dismiss behavior.
- [`interactive`](dismissbehavior/interactive.md) — The interactive dismiss behavior.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Closing windows

- [`dismissWindow`](environmentvalues/dismisswindow.md) — A window dismissal action stored in a view’s environment.
- [`DismissWindowAction`](dismisswindowaction.md) — An action that dismisses a window associated to a particular scene.
- [`dismiss`](environmentvalues/dismiss.md) — An action that dismisses the current presentation.
- [`DismissAction`](dismissaction.md) — An action that dismisses a presentation.
