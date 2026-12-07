---
title: "init(_:isExpanded:content:)"
path: /documentation/swiftui/disclosuregroup/init(_:isexpanded:content:)
url: https://developer.apple.com/documentation/swiftui/disclosuregroup/init(_:isexpanded:content:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# init(_:isExpanded:content:)

*Initializer*

Creates a disclosure group, using a provided localized string resource to create a text view for the label, and a binding to the expansion state (expanded or collapsed).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
@export(implementation) nonisolated init(_ titleResource: LocalizedStringResource, isExpanded: Binding<Bool>, @ContentBuilder content: @escaping () -> Content)
```

## Parameters

- `titleResource`: The localized label of `self` that describes the content of the disclosure group.
- `isExpanded`: A binding to a Boolean value that determines the group’s expansion state (expanded or collapsed).
- `content`: The content shown when the disclosure group expands.

## See Also

### Creating a disclosure group

- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates a disclosure group, using a provided localized string resource to create a text view for the label.
- [`init(content:label:)`](init(content_label_)~288fb1.md) — Creates a disclosure group with the given label and content views.
- [`init(isExpanded:content:label:)`](init(isexpanded_content_label_)~cec9ec.md) — Creates a disclosure group with the given label and content views, and a binding to the expansion state (expanded or collapsed).
