---
title: "credentialWithRelyingParty:clientDataHash:credentialID:attestationObject:"
path: /documentation/authenticationservices/aspasskeyregistrationcredential/credentialwithrelyingparty:clientdatahash:credentialid:attestationobject:
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential/credentialwithrelyingparty:clientdatahash:credentialid:attestationobject:
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# credentialWithRelyingParty:clientDataHash:credentialID:attestationObject:

*Type Method*

Creates and initializes a new passkey registration credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
+ (instancetype) credentialWithRelyingParty:(NSString *) relyingParty clientDataHash:(NSData *) clientDataHash credentialID:(NSData *) credentialID attestationObject:(NSData *) attestationObject;
```

## Parameters

- `relyingParty`: The relying party associated with this passkey.
- `clientDataHash`: A hash of the client data for this credential.
- `credentialID`: The identifier for this credential.
- `attestationObject`: The attestation object for this passkey, which may contain an attestation statement and authenticator data.

## Return Value

The credential object.

## See Also

### Creating a passkey registration credential

- [`init(relyingParty:clientDataHash:credentialID:attestationObject:)`](init(relyingparty_clientdatahash_credentialid_attestationobject_)~4870db.md) — Initializes a passkey registration credential object.
- [`initWithRelyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:`](initwithrelyingparty_clientdatahash_credentialid_attestationobject_extensionoutput_~3fe003.md) — Initializes a passkey registration credential object.
