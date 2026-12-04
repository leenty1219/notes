---
title: "CKDatabase.Scope.shared"
path: /documentation/cloudkit/ckdatabase/scope/shared
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/scope/shared
kind: case
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKDatabase.Scope.shared

*Case*

The shared database.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
case shared
```

## Discussion

Records in a shared database:

- Are available to share participants based on the permissions of the enclosing [`CKShare`](../../ckshare.md)
- Are not visible to the application developer via the Developer Portal.
- Are counted towards the originating owner’s iCloud account storage quota.

## See Also

### Database Scopes

- [`CKDatabase.Scope.public`](public.md) — The public database.
- [`CKDatabase.Scope.private`](private.md) — The private database.
