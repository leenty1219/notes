---
title: "objectID"
path: /documentation/coredata/nsincrementalstorenode/objectid
url: https://developer.apple.com/documentation/coredata/nsincrementalstorenode/objectid
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# objectID

*Instance Property*

The object ID that identifies the data stored by the receiver.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var objectID: NSManagedObjectID { get }
```

## See Also

### Managing Node Data

- [`update(withValues:version:)`](update(withvalues_version_)~39f6e1.md) — Update the values and version to reflect new data being saved to or loaded from the external store.
- [`value(for:)`](value(for_)~458305.md) — Returns the value for the given property.
- [`version`](version.md) — The version of data in the receiver.
