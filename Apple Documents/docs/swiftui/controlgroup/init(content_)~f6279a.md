---
title: "init(content:)"
path: /documentation/swiftui/controlgroup/init(content:)
url: https://developer.apple.com/documentation/swiftui/controlgroup/init(content:)
kind: init
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+"
---

# init(content:)

*Initializer*

Creates a new ControlGroup with the specified children

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+

```swift
nonisolated init(@ContentBuilder content: () -> Content)
```

## Parameters

- `content`: The children to display

## See Also

### Creating a control group

- [`init(content:label:)`](init(content_label_)~288fb1.md) — Creates a new control group with the specified content and a label.
- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates a new control group with the specified content that generates its label from a string.
