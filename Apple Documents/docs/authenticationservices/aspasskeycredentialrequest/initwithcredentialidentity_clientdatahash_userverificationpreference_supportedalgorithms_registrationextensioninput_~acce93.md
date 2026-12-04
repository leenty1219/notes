---
title: "initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:registrationExtensionInput:"
path: /documentation/authenticationservices/aspasskeycredentialrequest/initwithcredentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:registrationextensioninput:
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/initwithcredentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:registrationextensioninput:
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:registrationExtensionInput:

*Instance Method*

Initializes a passkey credential request, providing additional passkey registration data.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
- (instancetype) initWithCredentialIdentity:(ASPasskeyCredentialIdentity *) credentialIdentity clientDataHash:(NSData *) clientDataHash userVerificationPreference:(ASAuthorizationPublicKeyCredentialUserVerificationPreference) userVerificationPreference supportedAlgorithms:(NSArray<NSNumber *> *) supportedAlgorithms registrationExtensionInput:(ASPasskeyRegistrationCredentialExtensionInput *) registrationExtensionInput;
```

## Parameters

- `credentialIdentity`: The identity of the requested passkey credential.
- `clientDataHash`: The hash of the client data from the passkey authentication challenge.
- `userVerificationPreference`: The relying party’s user verification preference.
- `supportedAlgorithms`: A list of cryptographic signature algorithms that the relying party supports.
- `registrationExtensionInput`: Input for any requested passkey extensions.

## See Also

### Creating passkey credential requests

- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-1jihy~9185a5.md) — Initializes a passkey credential request, identifying supported algorithms by number.
- [`initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:`](initwithcredentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_~37e9e3.md) — Initializes a passkey credential request.
- [`initWithCredentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:assertionExtensionInput:`](initwithcredentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_assertionextensioninput_~6f6f36.md) — Initializes a passkey credential request, providing additional passkey registration data.
