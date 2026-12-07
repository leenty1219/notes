---
title: "ownerIdentity"
path: /documentation/cloudkit/ckshare/metadata/owneridentity
url: https://developer.apple.com/documentation/cloudkit/ckshare/metadata/owneridentity
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# ownerIdentity

*Instance Property*

The identity of the share’s owner.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var ownerIdentity: CKUserIdentity { get }
```

## See Also

### Accessing the Share

- [`share`](share.md) — The share that owns the metadata.
- [`containerIdentifier`](containeridentifier.md) — The ID of the share’s container.
