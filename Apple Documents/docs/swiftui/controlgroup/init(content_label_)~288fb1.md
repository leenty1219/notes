---
title: "init(content:label:)"
path: /documentation/swiftui/controlgroup/init(content:label:)
url: https://developer.apple.com/documentation/swiftui/controlgroup/init(content:label:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+"
---

# init(content:label:)

*Initializer*

Creates a new control group with the specified content and a label.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+

```swift
nonisolated init<C, L>(@ContentBuilder content: () -> C, @ContentBuilder label: () -> L) where Content == LabeledControlGroupContent<C, L>, C : View, L : View
```

## Parameters

- `content`: The content to display.
- `label`: A view that describes the purpose of the group.

## See Also

### Creating a control group

- [`init(content:)`](init(content_)~f6279a.md) — Creates a new ControlGroup with the specified children
- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates a new control group with the specified content that generates its label from a string.
