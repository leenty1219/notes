---
title: "SiriTipView"
path: /documentation/appintents/siritipview
url: https://developer.apple.com/documentation/appintents/siritipview
kind: struct
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SiriTipView

*Structure*

A SwiftUI view that displays the phrase someone uses to invoke an App Shortcut.

**Availability:** iOS 16.0+, iPadOS 16.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@MainActor @preconcurrency struct SiriTipView
```

## Overview

Use a [`SiriTipView`](siritipview.md) to display the spoken phrase for the intent you specify. Include an instance of your intent when you create the view, and bind the view to a Boolean to handle the view’s presentation. The following example shows how to configure a button for a reorder intent and bind it to an `isVisible` variable.

```swift
SiriTipView(intent: ReorderIntent(), isVisible: $isVisible)
    .siriTipViewStyle(.dark)
```

Note that you must use the [`AppIntent`](appintent.md) in an [`AppShortcut`](appshortcut.md). Otherwise this will display an empty view.

## Topics

### Creating the view

- [`init(intent:isVisible:)`](siritipview/init(intent_isvisible_)~b63e8c.md) — Creates a `SiriTipView` for the associated action that displays when the binding to a Boolean value is true .

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Tip views

- [`SiriTipUIView`](siritipuiview.md) — A view that displays the phrase a person uses to invoke an App Shortcut.
- [`SiriTipViewStyle`](siritipviewstyle.md) — The styles to apply to the tip views you use to display spoken phrases.
