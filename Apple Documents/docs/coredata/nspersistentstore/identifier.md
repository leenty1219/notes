---
title: "identifier"
path: /documentation/coredata/nspersistentstore/identifier
url: https://developer.apple.com/documentation/coredata/nspersistentstore/identifier
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# identifier

*Instance Property*

The unique identifier for the persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var identifier: String! { get set }
```

## Discussion

The identifier is used as part of the managed object IDs for each object in the store.

### Special Considerations

`NSPersistentStore` provides a default implementation to provide a globally unique identifier for the store instance.

## See Also

### Related Documentation

- [`metadata`](metadata.md) — The metadata for the persistent store.

### Managing Store Attributes

- [`isReadOnly`](isreadonly.md) — A Boolean value that indicates whether the persistent store is read-only.
- [`url`](url.md) — The URL for the persistent store.
