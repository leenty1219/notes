---
title: "init(isExpanded:content:label:)"
path: /documentation/swiftui/disclosuregroup/init(isexpanded:content:label:)
url: https://developer.apple.com/documentation/swiftui/disclosuregroup/init(isexpanded:content:label:)
kind: init
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# init(isExpanded:content:label:)

*Initializer*

Creates a disclosure group with the given label and content views, and a binding to the expansion state (expanded or collapsed).

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
nonisolated init(isExpanded: Binding<Bool>, @ContentBuilder content: @escaping () -> Content, @ContentBuilder label: () -> Label)
```

## Parameters

- `isExpanded`: A binding to a Boolean value that determines the group’s expansion state (expanded or collapsed).
- `content`: The content shown when the disclosure group expands.
- `label`: A view that describes the content of the disclosure group.

## See Also

### Creating a disclosure group

- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates a disclosure group, using a provided localized string resource to create a text view for the label.
- [`init(content:label:)`](init(content_label_)~288fb1.md) — Creates a disclosure group with the given label and content views.
- [`init(_:isExpanded:content:)`](init(__isexpanded_content_)~3e4003.md) — Creates a disclosure group, using a provided localized string resource to create a text view for the label, and a binding to the expansion state (expanded or collapsed).
