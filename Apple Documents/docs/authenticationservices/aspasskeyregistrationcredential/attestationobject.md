---
title: "attestationObject"
path: /documentation/authenticationservices/aspasskeyregistrationcredential/attestationobject
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential/attestationobject
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# attestationObject

*Instance Property*

The attestation object for this passkey.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var attestationObject: Data { get }
```

## Discussion

The relying party may use information in the attestation object to assess the origin of a passkey during registration.

## See Also

### Accessing credential information

- [`clientDataHash`](clientdatahash.md) — A hash of the client data for this credential.
- [`credentialID`](credentialid.md) — The identifier for this credential.
- [`relyingParty`](relyingparty.md) — The relying party associated with this passkey.
