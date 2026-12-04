---
title: "init(sections:content:)"
path: /documentation/swiftui/foreach/init(sections:content:)
url: https://developer.apple.com/documentation/swiftui/foreach/init(sections:content:)
kind: init
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(sections:content:)

*Initializer*

Creates an instance that uniquely identifies and creates views across updates based on the sections of a given view.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init<V>(sections view: V, @ContentBuilder content: @escaping (SectionConfiguration) -> Content) where Data == ForEachSectionCollection<Content>, ID == SectionConfiguration.ID, Content : View, V : View
```

## Parameters

- `view`: The view to extract the sections of.
- `content`: The content builder that creates views from sections

## See Also

### Creating a collection

- [`init(_:)`](init(__)~00a2b9.md) — Creates an instance that uniquely identifies and creates table rows across updates based on the identity of the underlying data.
- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates an instance that uniquely identifies and creates map content across updates based on the identity of the underlying data.
- [`init(_:id:content:)`](init(__id_content_)~722060.md) — Creates an instance that uniquely identifies and creates map content across updates based on the provided key path to the underlying data’s identifier.
- [`init(subviews:content:)`](init(subviews_content_)~220e23.md) — Creates an instance that uniquely identifies and creates views across updates based on the subviews of a given view.
