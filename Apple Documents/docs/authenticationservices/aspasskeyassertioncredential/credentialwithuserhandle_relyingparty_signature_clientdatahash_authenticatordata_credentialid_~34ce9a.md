---
title: "credentialWithUserHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:"
path: /documentation/authenticationservices/aspasskeyassertioncredential/credentialwithuserhandle:relyingparty:signature:clientdatahash:authenticatordata:credentialid:
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredential/credentialwithuserhandle:relyingparty:signature:clientdatahash:authenticatordata:credentialid:
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# credentialWithUserHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:

*Type Method*

Creates and initializes a new passkey assertion credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
+ (instancetype) credentialWithUserHandle:(NSData *) userHandle relyingParty:(NSString *) relyingParty signature:(NSData *) signature clientDataHash:(NSData *) clientDataHash authenticatorData:(NSData *) authenticatorData credentialID:(NSData *) credentialID;
```

## Parameters

- `userHandle`: The user handle of this passkey.
- `relyingParty`: The relying party associated with this passkey.
- `signature`: The cryptographic signature of this credential.
- `clientDataHash`: A hash of the client data for this credential.
- `authenticatorData`: The authenticator data of the application that created this credential.
- `credentialID`: The identifier for this credential.

## Return Value

The credential object.

## See Also

### Creating a passkey assertion credential

- [`init(userHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:)`](init(userhandle_relyingparty_signature_clientdatahash_authenticatordata_credentialid_)~2ab912.md) — Initializes a passkey assertion credential object.
- [`initWithUserHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:extensionOutput:`](initwithuserhandle_relyingparty_signature_clientdatahash_authenticatordata_credentialid_extensionoutput_~35a132.md) — Initializes a passkey assertion credential object, optionally specifying an extension output.
