---
title: "relyingParty"
path: /documentation/authenticationservices/aspasskeyassertioncredential/relyingparty
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredential/relyingparty
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# relyingParty

*Instance Property*

The relying party associated with this passkey.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var relyingParty: String { get }
```

## See Also

### Accessing credential information

- [`authenticatorData`](authenticatordata.md) — The authenticator data of the application that created this passkey assertion credential.
- [`clientDataHash`](clientdatahash.md) — A hash of the client data for this credential.
- [`credentialID`](credentialid.md) — The identifier for this credential.
- [`signature`](signature.md) — The cryptographic signature of this credential.
- [`userHandle`](userhandle.md) — The user handle of this passkey.
