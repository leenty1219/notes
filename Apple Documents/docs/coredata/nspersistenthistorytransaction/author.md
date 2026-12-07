---
title: "author"
path: /documentation/coredata/nspersistenthistorytransaction/author
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytransaction/author
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# author

*Instance Property*

A granular description of the context that made the persistent history change, if available.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var author: String? { get }
```

## Mentioned in

- [Consuming relevant store changes](../consuming-relevant-store-changes.md)

## Discussion

This property has a value if the managed object context set a [`transactionAuthor`](../nsmanagedobjectcontext/transactionauthor.md) before the save.

## See Also

### Inspecting Transaction Details

- [`bundleID`](bundleid.md) — The originating bundle’s identifier.
- [`changes`](changes.md) — The array of persistent history changes.
- [`contextName`](contextname.md) — The originating context’s name.
- [`processID`](processid.md) — The originating process’s identifier.
- [`storeID`](storeid.md) — The originating store’s identifier.
- [`timestamp`](timestamp.md) — The date of the persistent history change.
- [`token`](token.md) — The token that represents this transaction in the persistent history.
- [`transactionNumber`](transactionnumber.md) — The transaction’s numeric identifier.
