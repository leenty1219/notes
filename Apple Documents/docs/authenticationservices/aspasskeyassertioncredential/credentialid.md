---
title: "credentialID"
path: /documentation/authenticationservices/aspasskeyassertioncredential/credentialid
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredential/credentialid
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# credentialID

*Instance Property*

The identifier for this credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var credentialID: Data { get }
```

## See Also

### Accessing credential information

- [`authenticatorData`](authenticatordata.md) — The authenticator data of the application that created this passkey assertion credential.
- [`clientDataHash`](clientdatahash.md) — A hash of the client data for this credential.
- [`relyingParty`](relyingparty.md) — The relying party associated with this passkey.
- [`signature`](signature.md) — The cryptographic signature of this credential.
- [`userHandle`](userhandle.md) — The user handle of this passkey.
