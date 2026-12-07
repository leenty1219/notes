---
title: "AssistiveAccess"
path: /documentation/swiftui/assistiveaccess
url: https://developer.apple.com/documentation/swiftui/assistiveaccess
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AssistiveAccess

*Structure*

A scene that presents an interface appropriate for Assistive Access on iOS and iPadOS. On other platforms, this scene is unused.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
nonisolated struct AssistiveAccess<Content> where Content : View
```

## Topics

### Initializers

- [`init(content:)`](assistiveaccess/init(content_)~f6279a.md) — Creates an Assistive Access scene.

## Relationships

### Conforms To

- [`Scene`](scene.md) — A part of an app’s user interface with a life cycle managed by the system.

## See Also

### Using assistive access

- [`accessibilityAssistiveAccessEnabled`](environmentvalues/accessibilityassistiveaccessenabled.md) — A Boolean value that indicates whether Assistive Access is in use.
- [`assistiveAccessNavigationIcon(_:)`](view/assistiveaccessnavigationicon(__)~9c68d3.md) — Configures the view’s icon for purposes of navigation.
- [`assistiveAccessNavigationIcon(systemImage:)`](view/assistiveaccessnavigationicon(systemimage_)~ab3534.md) — Configures the view’s icon for purposes of navigation.
