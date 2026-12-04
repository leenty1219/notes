---
title: "clientDataHash"
path: /documentation/authenticationservices/aspasskeyregistrationcredential/clientdatahash
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential/clientdatahash
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# clientDataHash

*Instance Property*

A hash of the client data for this credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var clientDataHash: Data { get }
```

## See Also

### Accessing credential information

- [`attestationObject`](attestationobject.md) — The attestation object for this passkey.
- [`credentialID`](credentialid.md) — The identifier for this credential.
- [`relyingParty`](relyingparty.md) — The relying party associated with this passkey.
