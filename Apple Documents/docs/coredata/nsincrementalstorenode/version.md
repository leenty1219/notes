---
title: "version"
path: /documentation/coredata/nsincrementalstorenode/version
url: https://developer.apple.com/documentation/coredata/nsincrementalstorenode/version
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# version

*Instance Property*

The version of data in the receiver.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var version: UInt64 { get }
```

## Discussion

The version number is used by the persistent store coordinator to detect and handle merge conflicts. The version number should be stored with the record. The version number should (implicitly) start at zero (where zero indicates an unsaved object in memory) and be incremented by exactly one every time you save. In addition, you increment the version number when you or the Core Data framework have marked the associated managed object for optimistic locking.

## See Also

### Managing Node Data

- [`objectID`](objectid.md) — The object ID that identifies the data stored by the receiver.
- [`update(withValues:version:)`](update(withvalues_version_)~39f6e1.md) — Update the values and version to reflect new data being saved to or loaded from the external store.
- [`value(for:)`](value(for_)~458305.md) — Returns the value for the given property.
