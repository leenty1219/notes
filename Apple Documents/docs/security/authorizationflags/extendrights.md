---
title: "extendRights"
path: /documentation/security/authorizationflags/extendrights
url: https://developer.apple.com/documentation/security/authorizationflags/extendrights
kind: property
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# extendRights

*Type Property*

A flag that permits the Security Server to attempt to grant the rights requested.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var extendRights: AuthorizationFlags { get }
```

## Discussion

Once the Security Server denies one right, it ignores the remaining requested rights.
