---
title: "partialRights"
path: /documentation/security/authorizationflags/partialrights
url: https://developer.apple.com/documentation/security/authorizationflags/partialrights
kind: property
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# partialRights

*Type Property*

A flag that permits the Security Server to grant rights on an individual basis.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var partialRights: AuthorizationFlags { get }
```

## Discussion

If this and the [`extendRights`](extendrights.md) flags are set, the Security Server grants or denies rights on an individual basis and all rights are checked.
