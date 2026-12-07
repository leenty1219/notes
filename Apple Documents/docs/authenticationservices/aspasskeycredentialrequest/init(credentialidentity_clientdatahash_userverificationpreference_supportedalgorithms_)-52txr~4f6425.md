---
title: "init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)"
path: /documentation/authenticationservices/aspasskeycredentialrequest/init(credentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:)-52txr
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/init(credentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:)-52txr
kind: init
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)

*Initializer*

Initializes a passkey credential request, identifying supported algorithms with constants.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
convenience init(credentialIdentity: ASPasskeyCredentialIdentity, clientDataHash: Data, userVerificationPreference: ASAuthorizationPublicKeyCredentialUserVerificationPreference, supportedAlgorithms: [ASCOSEAlgorithmIdentifier])
```

## Parameters

- `credentialIdentity`: The identity of the requested passkey credential.
- `clientDataHash`: Hash of the client data from the passkey authentication challenge.
- `userVerificationPreference`: The relying party’s user verification preference.
- `supportedAlgorithms`: A list of cryptographic signature algorithms that the relying party supports.

## Discussion

For credential assertion requests, supply an empty array for the `supportedAlgorithms`. For credential registration requests, supply an array of one or more [`ASCOSEAlgorithmIdentifier`](../ascosealgorithmidentifier.md) values.

## See Also

### Creating passkey credential requests

- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-1jihy~9185a5.md) — Initializes a passkey credential request, identifying supported algorithms by number.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-9hsyv~277550.md) — Initializes a passkey credential request, providing additional passkey assertion data.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-1258o~95e7d1.md) — Initializes a passkey credential request, providing additional passkey registration data.
