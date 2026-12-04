---
title: "makeBody(configuration:)"
path: /documentation/swiftui/checkboxtogglestyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/checkboxtogglestyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "macOS 10.15+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a toggle checkbox.

**Availability:** macOS 10.15+

```swift
nonisolated func makeBody(configuration: CheckboxToggleStyle.Configuration) -> some View

```

## Parameters

- `configuration`: The properties of the toggle, including a label and a binding to the toggle’s state.

## Return Value

A view that represents a checkbox.

## Discussion

SwiftUI implements this required method of the [`ToggleStyle`](../togglestyle.md) protocol to define the behavior and appearance of the [`checkbox`](../togglestyle/checkbox.md) toggle style. Don’t call this method directly. Rather, the system calls this method for each [`Toggle`](../toggle.md) instance in a view hierarchy that’s styled as a checkbox.
