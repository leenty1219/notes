---
title: "onInsert(of:perform:)"
path: /documentation/swiftui/dynamicviewcontent/oninsert(of:perform:)
url: https://developer.apple.com/documentation/swiftui/dynamicviewcontent/oninsert(of:perform:)
kind: method
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# onInsert(of:perform:)

*Instance Method*

Sets the insert action for the dynamic view.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
nonisolated func onInsert(of supportedContentTypes: [UTType], perform action: @escaping (Int, [NSItemProvider]) -> Void) -> some DynamicViewContent

```

## Parameters

- `supportedContentTypes`: An array of UTI types that the dynamic view supports.
- `action`: A closure that SwiftUI invokes when elements are added to the view. The closure takes two arguments: The first argument is the offset relative to the dynamic view’s underlying collection of data. The second argument is an array of [`NSItemProvider`](../../foundation/nsitemprovider.md) items that represents the data that you want to insert.

## Return Value

A view that calls `action` when elements are inserted into the original view.

## See Also

### Responding to updates

- [`onDelete(perform:)`](ondelete(perform_)~568bca.md) — Sets the deletion action for the dynamic view. You must delete the corresponding item within `action`, as it will be called after the row has already been removed from the [`List`](../list.md).
- [`onMove(perform:)`](onmove(perform_)~1a9d5d.md) — Sets the move action for the dynamic view.
- [`dropDestination(for:action:)`](dropdestination(for_action_)~dc7190.md) — Sets the insert action for the dynamic view.
