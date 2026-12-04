---
title: "init(_:id:content:)"
path: /documentation/swiftui/foreach/init(_:id:content:)
url: https://developer.apple.com/documentation/swiftui/foreach/init(_:id:content:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+"
---

# init(_:id:content:)

*Initializer*

Creates an instance that uniquely identifies and creates map content across updates based on the provided key path to the underlying data’s identifier.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+

```swift
@MainActor init(_ data: Data, id: KeyPath<Data.Element, ID>, @MapContentBuilder content: @escaping (Data.Element) -> Content)
```

## Parameters

- `data`: The data that the [`ForEach`](../foreach.md) instance uses to create map content dynamically.
- `id`: The key path to the provided data’s identifier.
- `content`: The map content builder that creates map content dynamically.

## Mentioned in

- [Creating performant scrollable stacks](../creating-performant-scrollable-stacks.md)

## Discussion

It’s important that the `id` of a data element doesn’t change, unless the data element has been replaced with a new data element that has a new identity. If the `id` of a data element changes, then the map content generated from that data element will lose any current state and animations.

## See Also

### Creating a collection

- [`init(_:)`](init(__)~00a2b9.md) — Creates an instance that uniquely identifies and creates table rows across updates based on the identity of the underlying data.
- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates an instance that uniquely identifies and creates map content across updates based on the identity of the underlying data.
- [`init(sections:content:)`](init(sections_content_)~1c2690.md) — Creates an instance that uniquely identifies and creates views across updates based on the sections of a given view.
- [`init(subviews:content:)`](init(subviews_content_)~220e23.md) — Creates an instance that uniquely identifies and creates views across updates based on the subviews of a given view.
