---
title: "deletions"
path: /documentation/cloudkit/cksyncenginefetchedrecordzonechangesevent/deletions
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchedrecordzonechangesevent/deletions
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# deletions

*Instance Property*

The fetched record deletions.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSArray<CKSyncEngineFetchedRecordDeletion *> * deletions;
```

## See Also

### Accessing changes

- [`CKSyncEngineFetchedRecordDeletion`](../cksyncenginefetchedrecorddeletion.md) — An object that describes the deletion of an individual record.
- [`modifications`](modifications.md) — The fetched record modifications.
