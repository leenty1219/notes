---
title: "init(_:content:)"
path: /documentation/swiftui/controlgroup/init(_:content:)
url: https://developer.apple.com/documentation/swiftui/controlgroup/init(_:content:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+"
---

# init(_:content:)

*Initializer*

Creates a new control group with the specified content that generates its label from a string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+

```swift
@export(implementation) nonisolated init<C, S>(_ title: S, @ContentBuilder content: () -> C) where Content == LabeledControlGroupContent<C, Text>, C : View, S : StringProtocol
```

## Parameters

- `title`: A string that describes the contents of the group.
- `content`: The content to display.

## See Also

### Creating a control group

- [`init(content:)`](init(content_)~f6279a.md) — Creates a new ControlGroup with the specified children
- [`init(content:label:)`](init(content_label_)~288fb1.md) — Creates a new control group with the specified content and a label.
