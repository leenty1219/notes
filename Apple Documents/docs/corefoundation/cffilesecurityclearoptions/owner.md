---
title: "owner"
path: /documentation/corefoundation/cffilesecurityclearoptions/owner
url: https://developer.apple.com/documentation/corefoundation/cffilesecurityclearoptions/owner
kind: property
module: Core Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# owner

*Type Property*

Clear the (POSIX) owner ID.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var owner: CFFileSecurityClearOptions { get }
```

## See Also

### Constants

- [`accessControlList`](accesscontrollist.md) — Clear the access control list.
- [`group`](group.md) — Clear the (POSIX) group ID.
- [`groupUUID`](groupuuid.md) — Clear the group UUID (for the access control list).
- [`mode`](mode.md) — Clear the file’s mode (POSIX permissions).
- [`ownerUUID`](owneruuid.md) — Clear the owner UUID (for the access control list).
