---
title: "NSIndexPath"
path: /documentation/foundation/nsindexpath
url: https://developer.apple.com/documentation/foundation/nsindexpath
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSIndexPath

*Class*

A list of indexes that together represent the path to a specific location in a tree of nested arrays.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSIndexPath
```

## Overview

In Swift, this object bridges to [`IndexPath`](indexpath.md); use [`NSIndexPath`](nsindexpath.md) when you need reference semantics or other Foundation-specific behavior.

Each index in an index path represents the index into an array of children from one node in the tree to another, deeper, node. For example, the index path `1.4.3.2` specifies the path shown in [Figure 1](/documentation/foundation/nsindexpath#1965825).

![Index path “1.4.3.2”](https://developer.apple.com/images/com.apple.foundation/media-1965825.gif)

> **Note**
>
>  The UIKit framework adds programming interfaces to the `NSIndexPath` class of the Foundation framework to facilitate the identification of rows and sections in [`UITableView`](../uikit/uitableview.md) objects and the identification of items and sections in [`UICollectionView`](../uikit/uicollectionview.md) objects. The API consists of class factory methods and properties for accessing the various indexed values. You use the factory methods to create an index path for the corresponding table view or collection view.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`IndexPath`](indexpath.md) structure, which bridges to the [`NSIndexPath`](nsindexpath.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating and Initializing Index Paths

- [`init(index:)`](nsindexpath/init(index_)~acb784.md) — Initializes an index path with a single node.
- [`init(indexes:length:)`](nsindexpath/init(indexes_length_)~755fbe.md) — Initializes an index path with the given nodes and length.

### Using Special Node Names

- [`init(forRow:inSection:)`](nsindexpath/init(forrow_insection_)~c224bb.md) — Initializes an index path with the indexes of a specific row and section in a table view.
- [`init(forItem:inSection:)`](nsindexpath/init(foritem_insection_)~50e244.md) — Initializes an index path with the indexes of a specific item and section in a collection view.
- [`section`](nsindexpath/section.md) — An index number identifying a section in a table view or collection view.
- [`row`](nsindexpath/row.md) — An index number identifying a row in a section of a table view.
- [`item`](nsindexpath/item.md) — An index number identifying an item in a section of a collection view.

### Counting Nodes

- [`length`](nsindexpath/length.md) — The number of nodes in the index path.

### Adding and Removing Nodes

- [`adding(_:)`](nsindexpath/adding(__)~2866f2.md) — Returns an index path containing the nodes in the receiving index path plus another given index.
- [`removingLastIndex()`](nsindexpath/removinglastindex().md) — Returns an index path with the nodes in the receiving index path, excluding the last one.

### Comparing Index Paths

- [`compare(_:)`](nsindexpath/compare(__)~fdc881.md) — Indicates the depth-first traversal order of the receiving index path and another index path.

### Working with Indexes

- [`index(atPosition:)`](nsindexpath/index(atposition_)~462988.md) — Provides the value at a particular node in the index path.
- [`getIndexes(_:range:)`](nsindexpath/getindexes(__range_)~82dcad.md) — Copies the indexes stored in the index path from the positions specified by the position range into the specified indexes.
- [`getIndexes(_:)`](nsindexpath/getindexes(__)~75f32c.md) — Copies the objects contained in the index path into indexes. *(deprecated)*

### Initializers

- [`init(coder:)`](nsindexpath/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
