---
title: "storeID"
path: /documentation/coredata/nspersistenthistorytransaction/storeid
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytransaction/storeid
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# storeID

*Instance Property*

The originating store’s identifier.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var storeID: String { get }
```

## Mentioned in

- [Consuming relevant store changes](../consuming-relevant-store-changes.md)

## See Also

### Inspecting Transaction Details

- [`author`](author.md) — A granular description of the context that made the persistent history change, if available.
- [`bundleID`](bundleid.md) — The originating bundle’s identifier.
- [`changes`](changes.md) — The array of persistent history changes.
- [`contextName`](contextname.md) — The originating context’s name.
- [`processID`](processid.md) — The originating process’s identifier.
- [`timestamp`](timestamp.md) — The date of the persistent history change.
- [`token`](token.md) — The token that represents this transaction in the persistent history.
- [`transactionNumber`](transactionnumber.md) — The transaction’s numeric identifier.
