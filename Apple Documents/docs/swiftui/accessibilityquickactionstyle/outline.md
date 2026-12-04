---
title: "outline"
path: /documentation/swiftui/accessibilityquickactionstyle/outline
url: https://developer.apple.com/documentation/swiftui/accessibilityquickactionstyle/outline
kind: property
module: SwiftUI
platforms: "watchOS 9.0+"
---

# outline

*Type Property*

A presentation style that animates an outline around the view when the accessibility quick action is active.

**Availability:** watchOS 9.0+

```swift
@export(implementation) static var outline: AccessibilityQuickActionOutlineStyle { get }
```

## Discussion

Use the [`contentShape(_:_:eoFill:)`](../view/contentshape(____eofill_)~b33d56.md) modifier to provide a shape for [`focusEffect`](../contentshapekinds/focuseffect.md) if necessary.

The following example shows how to add an [`accessibilityQuickAction(style:content:)`](../view/accessibilityquickaction(style_content_)~7b2dfe.md) to play and pause music.

```swift
@State private var isPlaying = false

var body: some View {
    PlayButton(isPlaying: $isPlaying)
        .contentShape(.focusEffect, Circle())
        .accessibilityQuickAction(style: .outline) {
            Button(isPlaying ? "Pause" : "Play") {
                isPlaying.toggle()
            }
        }
}
```

## See Also

### Getting built-in menu styles

- [`prompt`](prompt.md) — A presentation style that displays a prompt to the user when the accessibility quick action is active.
