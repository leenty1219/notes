---
title: "init(relyingParty:clientDataHash:credentialID:attestationObject:)"
path: /documentation/authenticationservices/aspasskeyregistrationcredential/init(relyingparty:clientdatahash:credentialid:attestationobject:)
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential/init(relyingparty:clientdatahash:credentialid:attestationobject:)
kind: init
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# init(relyingParty:clientDataHash:credentialID:attestationObject:)

*Initializer*

Initializes a passkey registration credential object.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
init(relyingParty: String, clientDataHash: Data, credentialID: Data, attestationObject: Data)
```

## Parameters

- `relyingParty`: The relying party associated with this passkey.
- `clientDataHash`: A hash of the client data for this credential.
- `credentialID`: The identifier for this credential.
- `attestationObject`: The attestation object for this passkey, which may contain an attestation statement and authenticator data.

## See Also

### Creating a passkey registration credential

- [`init(relyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:)`](init(relyingparty_clientdatahash_credentialid_attestationobject_extensionoutput_)~fe3183.md) — Initializes a passkey registration credential object.
