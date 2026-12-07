---
title: "ShortcutsLink"
path: /documentation/appintents/shortcutslink
url: https://developer.apple.com/documentation/appintents/shortcutslink
kind: struct
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS"
---

# ShortcutsLink

*Structure*

A button that brings users to the current app’s App Shortcuts page in the Shortcuts app.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS

```swift
@MainActor @preconcurrency struct ShortcutsLink
```

## Overview

You can create a button by calling the initializer with an additional closure, which gets called whenever the button is tapped before opening the Shortcuts app.

```swift
ShortcutsLink(action: handleTap)
    .shortcutsLinkStyle(.dark)
```

## Topics

### Initializers

- [`init(action:)`](shortcutslink/init(action_)~4e6871.md) — Creates a link that launches Shortcuts and then executes the specified closure.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Buttons

- [`ShortcutsUIButton`](shortcutsuibutton.md) — A button that opens the current app’s page in the Shortcuts app.
- [`ShortcutsLinkStyle`](shortcutslinkstyle.md) — The styles to apply to buttons you use to open your app’s page in the Shortcuts app.
