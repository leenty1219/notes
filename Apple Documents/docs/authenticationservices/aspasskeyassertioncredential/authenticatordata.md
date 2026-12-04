---
title: "authenticatorData"
path: /documentation/authenticationservices/aspasskeyassertioncredential/authenticatordata
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredential/authenticatordata
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# authenticatorData

*Instance Property*

The authenticator data of the application that created this passkey assertion credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var authenticatorData: Data { get }
```

## See Also

### Accessing credential information

- [`clientDataHash`](clientdatahash.md) — A hash of the client data for this credential.
- [`credentialID`](credentialid.md) — The identifier for this credential.
- [`relyingParty`](relyingparty.md) — The relying party associated with this passkey.
- [`signature`](signature.md) — The cryptographic signature of this credential.
- [`userHandle`](userhandle.md) — The user handle of this passkey.
