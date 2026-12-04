---
title: "init(userHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:)"
path: /documentation/authenticationservices/aspasskeyassertioncredential/init(userhandle:relyingparty:signature:clientdatahash:authenticatordata:credentialid:)
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredential/init(userhandle:relyingparty:signature:clientdatahash:authenticatordata:credentialid:)
kind: init
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# init(userHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:)

*Initializer*

Initializes a passkey assertion credential object.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
init(userHandle: Data, relyingParty: String, signature: Data, clientDataHash: Data, authenticatorData: Data, credentialID: Data)
```

## Parameters

- `userHandle`: The user handle of this passkey.
- `relyingParty`: The relying party associated with this passkey.
- `signature`: The cryptographic signature of this credential.
- `clientDataHash`: A hash of the client data for this credential.
- `authenticatorData`: The authenticator data of the application that created this credential.
- `credentialID`: The identifier for this credential.

## See Also

### Creating a passkey assertion credential

- [`init(userHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:extensionOutput:)`](init(userhandle_relyingparty_signature_clientdatahash_authenticatordata_credentialid_extensionoutput_)~0e2095.md) — Initializes a passkey assertion credential object, optionally specifying an extension output.
