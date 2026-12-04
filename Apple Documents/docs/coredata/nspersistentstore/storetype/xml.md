---
title: "xml"
path: /documentation/coredata/nspersistentstore/storetype/xml
url: https://developer.apple.com/documentation/coredata/nspersistentstore/storetype/xml
kind: property
module: Core Data
platforms: "macOS 12.0+"
---

# xml

*Type Property*

A store that reads from and writes to a persistent XML file.

**Availability:** macOS 12.0+

```swift
static let xml: NSPersistentStore.StoreType
```

## Discussion

An XML store is atomic, which means Core Data reads and writes the file in its entirety. This behavior is different from a [`sqlite`](sqlite.md) store, which you can partially modify.

## See Also

### Store Types

- [`binary`](binary.md) — A store that reads from and writes to a persistent binary file.
- [`inMemory`](inmemory.md) — An ephemeral store that reads from and writes to memory only.
- [`sqlite`](sqlite.md) — A store that reads from and writes to a persistent SQLite database.
