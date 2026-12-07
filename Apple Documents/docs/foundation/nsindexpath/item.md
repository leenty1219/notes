---
title: "item"
path: /documentation/foundation/nsindexpath/item
url: https://developer.apple.com/documentation/foundation/nsindexpath/item
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# item

*Instance Property*

An index number identifying an item in a section of a collection view.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var item: Int { get }
```

## Discussion

The section the item is in is identified by the value of [`section`](section.md).

## See Also

### Using Special Node Names

- [`init(forRow:inSection:)`](init(forrow_insection_)~c224bb.md) — Initializes an index path with the indexes of a specific row and section in a table view.
- [`init(forItem:inSection:)`](init(foritem_insection_)~50e244.md) — Initializes an index path with the indexes of a specific item and section in a collection view.
- [`section`](section.md) — An index number identifying a section in a table view or collection view.
- [`row`](row.md) — An index number identifying a row in a section of a table view.
