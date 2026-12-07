---
title: "init(relyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:)"
path: /documentation/authenticationservices/aspasskeyregistrationcredential/init(relyingparty:clientdatahash:credentialid:attestationobject:extensionoutput:)
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential/init(relyingparty:clientdatahash:credentialid:attestationobject:extensionoutput:)
kind: init
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# init(relyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:)

*Initializer*

Initializes a passkey registration credential object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
convenience init(relyingParty: String, clientDataHash: Data, credentialID: Data, attestationObject: Data, extensionOutput: ASPasskeyRegistrationCredentialExtensionOutput?)
```

## Parameters

- `relyingParty`: The relying party associated with the passkey.
- `clientDataHash`: A hash of the client data for the credential.
- `credentialID`: The identifier for the credential.
- `attestationObject`: The attestation object for the passkey, which may contain an attestation statement and authenticator data.
- `extensionOutput`: The extension output data.

## See Also

### Creating a passkey registration credential

- [`init(relyingParty:clientDataHash:credentialID:attestationObject:)`](init(relyingparty_clientdatahash_credentialid_attestationobject_)~4870db.md) — Initializes a passkey registration credential object.
