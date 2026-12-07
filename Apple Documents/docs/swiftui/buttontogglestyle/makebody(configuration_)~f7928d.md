---
title: "makeBody(configuration:)"
path: /documentation/swiftui/buttontogglestyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/buttontogglestyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 9.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a toggle button.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func makeBody(configuration: ButtonToggleStyle.Configuration) -> some View

```

## Parameters

- `configuration`: The properties of the toggle, including a label and a binding to the toggle’s state.

## Return Value

A view that acts as a button that controls a Boolean state.

## Discussion

SwiftUI implements this required method of the [`ToggleStyle`](../togglestyle.md) protocol to define the behavior and appearance of the [`button`](../togglestyle/button.md) toggle style. Don’t call this method directly; the system calls this method for each [`Toggle`](../toggle.md) instance in a view hierarchy that’s styled as a button.
