---
title: "init(forItem:inSection:)"
path: /documentation/foundation/nsindexpath/init(foritem:insection:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/init(foritem:insection:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# init(forItem:inSection:)

*Initializer*

Initializes an index path with the indexes of a specific item and section in a collection view.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(forItem item: Int, inSection section: Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
convenience init(item: Int, section: Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
init(forItem item: Int, inSection section: Int)
```
*Platforms: macOS*

## Parameters

- `item`: An index number identifying an item in a [`UICollectionView`](../../uikit/uicollectionview.md) object in a section identified by the `section` parameter.
- `section`: An index number identifying a section in a [`UICollectionView`](../../uikit/uicollectionview.md) object.

## Return Value

An [`NSIndexPath`](../nsindexpath.md) object.

## See Also

### Using Special Node Names

- [`init(forRow:inSection:)`](init(forrow_insection_)~c224bb.md) — Initializes an index path with the indexes of a specific row and section in a table view.
- [`section`](section.md) — An index number identifying a section in a table view or collection view.
- [`row`](row.md) — An index number identifying a row in a section of a table view.
- [`item`](item.md) — An index number identifying an item in a section of a collection view.
