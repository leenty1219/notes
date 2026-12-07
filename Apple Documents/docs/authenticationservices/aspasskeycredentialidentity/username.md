---
title: "userName"
path: /documentation/authenticationservices/aspasskeycredentialidentity/username
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity/username
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# userName

*Instance Property*

The username of this passkey credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var userName: String { get }
```

## Discussion

The passkey reports its `userName` value as its [`user`](../ascredentialidentity/user.md).

## See Also

### Associating a user

- [`userHandle`](userhandle.md) — The user handle of this passkey credential.
