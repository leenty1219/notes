---
title: "init(_:)"
path: /documentation/swiftui/foreach/init(_:)
url: https://developer.apple.com/documentation/swiftui/foreach/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 12.0+, visionOS 1.0+"
---

# init(_:)

*Initializer*

Creates an instance that uniquely identifies and creates table rows across updates based on the identity of the underlying data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 12.0+, visionOS 1.0+

```swift
@export(implementation) nonisolated init(_ data: Data) where ID == Data.Element.ID, Content == TableRow<Data.Element>, Data.Element : Identifiable
```

## Parameters

- `data`: The identified data that the [`ForEach`](../foreach.md) instance uses to create table rows dynamically.

## Discussion

The following example creates a `Person` type that conforms to [`Identifiable`](../../swift/identifiable.md), and an array of this type called `people`. A `ForEach` instance iterates over the array, producing new [`TableRow`](../tablerow.md) instances implicitly.

```swift
private struct Person: Identifiable {
    var id = UUID()
    var name: String
}

@State private var people: [Person] = /* ... */

Table(of: Person.self) {
    TableColumn("ID", value: \.id.uuidString)
    TableColumn("Name", value: \.name)
} rows: {
    Section("Team") {
        /* This is equivalent to the line below:
        ForEach(people) { TableRow($0) }
        */
        ForEach(people)
    }
}
```

## See Also

### Creating a collection

- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates an instance that uniquely identifies and creates map content across updates based on the identity of the underlying data.
- [`init(_:id:content:)`](init(__id_content_)~722060.md) — Creates an instance that uniquely identifies and creates map content across updates based on the provided key path to the underlying data’s identifier.
- [`init(sections:content:)`](init(sections_content_)~1c2690.md) — Creates an instance that uniquely identifies and creates views across updates based on the sections of a given view.
- [`init(subviews:content:)`](init(subviews_content_)~220e23.md) — Creates an instance that uniquely identifies and creates views across updates based on the subviews of a given view.
