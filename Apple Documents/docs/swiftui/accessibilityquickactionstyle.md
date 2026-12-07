---
title: "AccessibilityQuickActionStyle"
path: /documentation/swiftui/accessibilityquickactionstyle
url: https://developer.apple.com/documentation/swiftui/accessibilityquickactionstyle
kind: protocol
module: SwiftUI
platforms: "watchOS 9.0+"
---

# AccessibilityQuickActionStyle

*Protocol*

A type that describes the presentation style of an accessibility quick action.

**Availability:** watchOS 9.0+

```swift
protocol AccessibilityQuickActionStyle
```

## Topics

### Getting built-in menu styles

- [`outline`](accessibilityquickactionstyle/outline.md) — A presentation style that animates an outline around the view when the accessibility quick action is active.
- [`prompt`](accessibilityquickactionstyle/prompt.md) — A presentation style that displays a prompt to the user when the accessibility quick action is active.

### Supporting types

- [`AccessibilityQuickActionOutlineStyle`](accessibilityquickactionoutlinestyle.md) — A presentation style that displays a prompt to the user when the accessibility quick action is active.
- [`AccessibilityQuickActionPromptStyle`](accessibilityquickactionpromptstyle.md) — A presentation style that displays a prompt to the user when the accessibility quick action is active.

## Relationships

### Conforming Types

- [`AccessibilityQuickActionOutlineStyle`](accessibilityquickactionoutlinestyle.md) — A presentation style that displays a prompt to the user when the accessibility quick action is active.
- [`AccessibilityQuickActionPromptStyle`](accessibilityquickactionpromptstyle.md) — A presentation style that displays a prompt to the user when the accessibility quick action is active.

## See Also

### Offering Quick Actions to people

- [`accessibilityQuickAction(style:content:)`](view/accessibilityquickaction(style_content_)~7b2dfe.md) — Adds a quick action to be shown by the system when active.
- [`accessibilityQuickAction(style:isActive:content:)`](view/accessibilityquickaction(style_isactive_content_)~38dd36.md) — Adds a quick action to be shown by the system when active.
