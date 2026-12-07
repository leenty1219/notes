---
title: "isTemporaryID"
path: /documentation/coredata/nsmanagedobjectid/istemporaryid
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectid/istemporaryid
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isTemporaryID

*Instance Property*

A Boolean value that indicates whether the object ID is temporary.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isTemporaryID: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver is temporary, otherwise [`false`](../../swift/false.md). Most object IDs return [`false`](../../swift/false.md). New objects inserted into a managed object context are assigned a temporary ID which is replaced with a permanent one once the object gets saved to a persistent store.

## See Also

### Getting Managed Object ID Information

- [`entity`](entity.md) — The entity description associated with the object ID.
- [`persistentStore`](persistentstore.md) — The persistent store that fetched the object for the object ID.
- [`uriRepresentation()`](urirepresentation().md) — Returns a URI that provides an archiveable reference to the object for the object ID.
