---
title: "userHandle"
path: /documentation/authenticationservices/aspasskeycredentialidentity/userhandle
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity/userhandle
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# userHandle

*Instance Property*

The user handle of this passkey credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var userHandle: Data { get }
```

## Discussion

Use the user handle, along with the [`credentialID`](credentialid.md), to identify the correct credential to use for a given relying party request.

## See Also

### Associating a user

- [`userName`](username.md) — The username of this passkey credential.
