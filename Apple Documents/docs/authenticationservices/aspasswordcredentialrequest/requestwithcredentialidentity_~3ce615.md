---
title: "requestWithCredentialIdentity:"
path: /documentation/authenticationservices/aspasswordcredentialrequest/requestwithcredentialidentity:
url: https://developer.apple.com/documentation/authenticationservices/aspasswordcredentialrequest/requestwithcredentialidentity:
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# requestWithCredentialIdentity:

*Type Method*

Creates and initializes a password credential request object.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
+ (instancetype) requestWithCredentialIdentity:(ASPasswordCredentialIdentity *) credentialIdentity;
```

## Parameters

- `credentialIdentity`: The credential identity for the requested password.

## Return Value

The created object.

## See Also

### Creating password credential requests

- [`init(credentialIdentity:)`](init(credentialidentity_)~7c79a6.md) — Initializes a password credential request object.
