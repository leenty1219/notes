---
title: "init(forRow:inSection:)"
path: /documentation/foundation/nsindexpath/init(forrow:insection:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/init(forrow:insection:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+"
---

# init(forRow:inSection:)

*Initializer*

Initializes an index path with the indexes of a specific row and section in a table view.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(forRow row: Int, inSection section: Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
convenience init(row: Int, section: Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

## Parameters

- `row`: An index number identifying a row in a [`UITableView`](../../uikit/uitableview.md) object in a section identified by `section`.
- `section`: An index number identifying a section in a [`UITableView`](../../uikit/uitableview.md) object.

## Return Value

An [`NSIndexPath`](../nsindexpath.md) object.

## See Also

### Using Special Node Names

- [`init(forItem:inSection:)`](init(foritem_insection_)~50e244.md) — Initializes an index path with the indexes of a specific item and section in a collection view.
- [`section`](section.md) — An index number identifying a section in a table view or collection view.
- [`row`](row.md) — An index number identifying a row in a section of a table view.
- [`item`](item.md) — An index number identifying an item in a section of a collection view.
