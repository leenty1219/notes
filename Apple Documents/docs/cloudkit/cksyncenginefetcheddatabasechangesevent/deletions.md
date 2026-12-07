---
title: "deletions"
path: /documentation/cloudkit/cksyncenginefetcheddatabasechangesevent/deletions
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetcheddatabasechangesevent/deletions
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# deletions

*Instance Property*

The fetched record zone deletions.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSArray<CKSyncEngineFetchedZoneDeletion *> * deletions;
```

## See Also

### Accessing changes

- [`CKSyncEngineFetchedZoneDeletion`](../cksyncenginefetchedzonedeletion.md) — An object that describes the deletion of a record zone.
- [`modifications`](modifications.md) — The fetched record zone modifications.
