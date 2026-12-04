---
title: "row"
path: /documentation/foundation/nsindexpath/row
url: https://developer.apple.com/documentation/foundation/nsindexpath/row
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+"
---

# row

*Instance Property*

An index number identifying a row in a section of a table view.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+

```swift
var row: Int { get }
```

## Discussion

The section the row is in is identified by the value of [`section`](section.md).

## See Also

### Using Special Node Names

- [`init(forRow:inSection:)`](init(forrow_insection_)~c224bb.md) — Initializes an index path with the indexes of a specific row and section in a table view.
- [`init(forItem:inSection:)`](init(foritem_insection_)~50e244.md) — Initializes an index path with the indexes of a specific item and section in a collection view.
- [`section`](section.md) — An index number identifying a section in a table view or collection view.
- [`item`](item.md) — An index number identifying an item in a section of a collection view.
