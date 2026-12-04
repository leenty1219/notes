---
title: "DynamicViewContent"
path: /documentation/swiftui/dynamicviewcontent
url: https://developer.apple.com/documentation/swiftui/dynamicviewcontent
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# DynamicViewContent

*Protocol*

A type of view that generates views from an underlying collection of data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol DynamicViewContent<Data> : View
```

## Topics

### Managing the data

- [`data`](dynamicviewcontent/data-swift.property.md) — The collection of underlying data.
- [`Data`](dynamicviewcontent/data-swift.associatedtype.md) — The type of the underlying collection of data.

### Responding to updates

- [`onDelete(perform:)`](dynamicviewcontent/ondelete(perform_)~568bca.md) — Sets the deletion action for the dynamic view. You must delete the corresponding item within `action`, as it will be called after the row has already been removed from the [`List`](list.md).
- [`onInsert(of:perform:)`](dynamicviewcontent/oninsert(of_perform_)~03f8b7.md) — Sets the insert action for the dynamic view.
- [`onMove(perform:)`](dynamicviewcontent/onmove(perform_)~1a9d5d.md) — Sets the move action for the dynamic view.
- [`dropDestination(for:action:)`](dynamicviewcontent/dropdestination(for_action_)~dc7190.md) — Sets the insert action for the dynamic view.

### Reordering

- [`reorderable()`](dynamicviewcontent/reorderable().md) — Enables reordering of views from this content inside the scope of a reorderable container modifier.
- [`reorderable(collectionID:)`](dynamicviewcontent/reorderable(collectionid_)~5576f3.md) — Enables reordering views from this content within and between sections in the scope of a reorderable container modifier.

### Deprecated symbols

- [`onInsert(of:perform:)`](dynamicviewcontent/oninsert(of_perform_)-40hwa~9dea53.md) — Sets the insert action for the dynamic view. *(deprecated)*

## Relationships

### Inherits From

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

### Conforming Types

- [`ForEach`](foreach.md) — A structure that computes views on demand from an underlying collection of identified data.
- [`ModifiedContent`](modifiedcontent.md) — A value with a modifier applied to it.

## See Also

### Iterating over dynamic data

- [`ForEach`](foreach.md) — A structure that computes views on demand from an underlying collection of identified data.
- [`ForEachSectionCollection`](foreachsectioncollection.md) — A collection which allows a view to be treated as a collection of its sections in a for each loop.
- [`ForEachSubviewCollection`](foreachsubviewcollection.md) — A collection which allows a view to be treated as a collection of its subviews in a for each loop.
