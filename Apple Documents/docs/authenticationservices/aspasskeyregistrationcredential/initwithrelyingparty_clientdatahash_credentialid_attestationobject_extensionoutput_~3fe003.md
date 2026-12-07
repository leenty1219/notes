---
title: "initWithRelyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:"
path: /documentation/authenticationservices/aspasskeyregistrationcredential/initwithrelyingparty:clientdatahash:credentialid:attestationobject:extensionoutput:
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential/initwithrelyingparty:clientdatahash:credentialid:attestationobject:extensionoutput:
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# initWithRelyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:

*Instance Method*

Initializes a passkey registration credential object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
- (instancetype) initWithRelyingParty:(NSString *) relyingParty clientDataHash:(NSData *) clientDataHash credentialID:(NSData *) credentialID attestationObject:(NSData *) attestationObject extensionOutput:(ASPasskeyRegistrationCredentialExtensionOutput *) extensionOutput;
```

## Parameters

- `relyingParty`: The relying party associated with the passkey.
- `clientDataHash`: A hash of the client data for the credential.
- `credentialID`: The identifier for the credential.
- `attestationObject`: The attestation object for the passkey, which may contain an attestation statement and authenticator data.
- `extensionOutput`: The extension output data, if any.

## Return Value

The credential object.

## See Also

### Creating a passkey registration credential

- [`credentialWithRelyingParty:clientDataHash:credentialID:attestationObject:`](credentialwithrelyingparty_clientdatahash_credentialid_attestationobject_~71d3e6.md) — Creates and initializes a new passkey registration credential.
- [`init(relyingParty:clientDataHash:credentialID:attestationObject:)`](init(relyingparty_clientdatahash_credentialid_attestationobject_)~4870db.md) — Initializes a passkey registration credential object.
