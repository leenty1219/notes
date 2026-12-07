---
title: "prompt"
path: /documentation/swiftui/accessibilityquickactionstyle/prompt
url: https://developer.apple.com/documentation/swiftui/accessibilityquickactionstyle/prompt
kind: property
module: SwiftUI
platforms: "watchOS 9.0+"
---

# prompt

*Type Property*

A presentation style that displays a prompt to the user when the accessibility quick action is active.

**Availability:** watchOS 9.0+

```swift
@export(implementation) static var prompt: AccessibilityQuickActionPromptStyle { get }
```

## Discussion

The following example shows how to add an [`accessibilityQuickAction(style:content:)`](../view/accessibilityquickaction(style_content_)~7b2dfe.md) to pause and resume a workout.

```swift
@State private var isPaused = false

var body: some View {
    WorkoutView(isPaused: $isPaused)
        .accessibilityQuickAction(style: .prompt) {
            Button(isPaused ? "Resume" : "Pause") {
                isPaused.toggle()
            }
        }
}
```

## See Also

### Getting built-in menu styles

- [`outline`](outline.md) — A presentation style that animates an outline around the view when the accessibility quick action is active.
