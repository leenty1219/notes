---
title: "init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)"
path: /documentation/authenticationservices/aspasskeycredentialrequest/init(credentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:extensioninput:)-1258o
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/init(credentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:extensioninput:)-1258o
kind: init
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)

*Initializer*

Initializes a passkey credential request, providing additional passkey registration data.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
convenience init(credentialIdentity: ASPasskeyCredentialIdentity, clientDataHash: Data, userVerificationPreference: ASAuthorizationPublicKeyCredentialUserVerificationPreference, supportedAlgorithms: [ASCOSEAlgorithmIdentifier], extensionInput: ASPasskeyRegistrationCredentialExtensionInput?)
```

## Parameters

- `credentialIdentity`: The identity of the requested passkey credential.
- `clientDataHash`: The hash of the client data from the passkey authentication challenge.
- `userVerificationPreference`: The relying party’s user verification preference.
- `supportedAlgorithms`: A list of cryptographic signature algorithms that the relying party supports.
- `extensionInput`: Input for any requested passkey extensions.

## Discussion

For credential assertion requests, supply an empty array for `supportedAlgorithms`. For credential registration requests, supply an array of one or more [`ASCOSEAlgorithmIdentifier`](../ascosealgorithmidentifier.md) values.

## See Also

### Creating passkey credential requests

- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-1jihy~9185a5.md) — Initializes a passkey credential request, identifying supported algorithms by number.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-52txr~4f6425.md) — Initializes a passkey credential request, identifying supported algorithms with constants.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-9hsyv~277550.md) — Initializes a passkey credential request, providing additional passkey assertion data.
