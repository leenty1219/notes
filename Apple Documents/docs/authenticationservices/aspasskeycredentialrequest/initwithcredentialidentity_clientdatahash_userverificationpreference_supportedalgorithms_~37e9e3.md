---
title: "initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:"
path: /documentation/authenticationservices/aspasskeycredentialrequest/initwithcredentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/initwithcredentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:

*Instance Method*

Initializes a passkey credential request.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
- (instancetype) initWithCredentialIdentity:(ASPasskeyCredentialIdentity *) credentialIdentity clientDataHash:(NSData *) clientDataHash userVerificationPreference:(ASAuthorizationPublicKeyCredentialUserVerificationPreference) userVerificationPreference supportedAlgorithms:(NSArray<NSNumber *> *) supportedAlgorithms;
```

## Parameters

- `credentialIdentity`: The identity of the requested passkey credential.
- `clientDataHash`: Hash of the client data from the passkey authentication challenge.
- `userVerificationPreference`: The relying party’s user verification preference.
- `supportedAlgorithms`: An array of numbers that represent cryptographic signature algorithms the identifying party supports.

## Return Value

An initialized passkey credential request.

## Discussion

For credential assertion requests, supply an empty array for the `supportedAlgorithms`. For credential registration requests, supply an array of one or more numbers from the Internet Assigned Numbers Authority (IANA) [Concise Binary Object Representation Object Signing and Encryption (COSE) algorithms registry](https://www.iana.org/assignments/cose/cose.xhtml#algorithms) as [`NSNumber`](../../foundation/nsnumber.md) objects.

## See Also

### Creating passkey credential requests

- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-1jihy~9185a5.md) — Initializes a passkey credential request, identifying supported algorithms by number.
- [`initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:assertionExtensionInput:`](initwithcredentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_assertionextensioninput_~6f6f36.md) — Initializes a passkey credential request, providing additional passkey registration data.
- [`initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:registrationExtensionInput:`](initwithcredentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_registrationextensioninput_~acce93.md) — Initializes a passkey credential request, providing additional passkey registration data.
