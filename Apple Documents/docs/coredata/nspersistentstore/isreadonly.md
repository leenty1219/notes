---
title: "isReadOnly"
path: /documentation/coredata/nspersistentstore/isreadonly
url: https://developer.apple.com/documentation/coredata/nspersistentstore/isreadonly
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isReadOnly

*Instance Property*

A Boolean value that indicates whether the persistent store is read-only.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isReadOnly: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the receiver is read-only, otherwise [`false`](../../swift/false.md).

## See Also

### Managing Store Attributes

- [`identifier`](identifier.md) — The unique identifier for the persistent store.
- [`url`](url.md) — The URL for the persistent store.
