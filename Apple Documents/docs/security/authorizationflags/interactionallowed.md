---
title: "interactionAllowed"
path: /documentation/security/authorizationflags/interactionallowed
url: https://developer.apple.com/documentation/security/authorizationflags/interactionallowed
kind: property
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# interactionAllowed

*Type Property*

A flag that permits user interaction as needed.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var interactionAllowed: AuthorizationFlags { get }
```

## Discussion

If this flag is set, the Security Server is permitted to interact with the user as needed.
