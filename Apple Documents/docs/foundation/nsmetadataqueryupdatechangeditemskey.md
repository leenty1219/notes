---
title: "NSMetadataQueryUpdateChangedItemsKey"
path: /documentation/foundation/nsmetadataqueryupdatechangeditemskey
url: https://developer.apple.com/documentation/foundation/nsmetadataqueryupdatechangeditemskey
kind: var
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMetadataQueryUpdateChangedItemsKey

*Global Variable*

The key for retrieving an array of items that have changed in the query result. By default, this array contains [`NSMetadataItem`](nsmetadataitem.md) objects, representing the query’s results; however, the query’s delegate can substitute these objects with instances of a different class.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSMetadataQueryUpdateChangedItemsKey: String
```

## See Also

### Constants

- [`NSMetadataQueryUpdateAddedItemsKey`](nsmetadataqueryupdateaddeditemskey.md) — The key for retrieving an array of items added to the query result. By default, this array contains [`NSMetadataItem`](nsmetadataitem.md) objects, representing the query’s results; however, the query’s delegate can substitute these objec...
- [`NSMetadataQueryUpdateRemovedItemsKey`](nsmetadataqueryupdateremoveditemskey.md) — The key for retrieving an array of items removed from the query result. By default, this array contains [`NSMetadataItem`](nsmetadataitem.md) objects, representing the query’s results; however, the query’s delegate can substitute these o...
