---
title: "credentialID"
path: /documentation/authenticationservices/aspasskeycredentialidentity/credentialid
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity/credentialid
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# credentialID

*Instance Property*

The credential identifier for this passkey credential identity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var credentialID: Data { get }
```

## Discussion

Use the credential identifier, along with the [`userHandle`](userhandle.md), to identify the correct credential to use for a given relying party request.

## See Also

### Distinguishing identities

- [`recordIdentifier`](recordidentifier.md) — A string used to correlate this identity to a record in your app’s own database.
