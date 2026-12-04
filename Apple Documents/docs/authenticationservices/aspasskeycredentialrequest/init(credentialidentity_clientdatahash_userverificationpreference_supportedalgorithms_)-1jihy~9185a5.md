---
title: "init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)"
path: /documentation/authenticationservices/aspasskeycredentialrequest/init(credentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:)-1jihy
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/init(credentialidentity:clientdatahash:userverificationpreference:supportedalgorithms:)-1jihy
kind: init
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)

*Initializer*

Initializes a passkey credential request, identifying supported algorithms by number.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
convenience init(credentialIdentity: ASPasskeyCredentialIdentity, clientDataHash: Data, userVerificationPreference: ASAuthorizationPublicKeyCredentialUserVerificationPreference, supportedAlgorithms: [NSNumber])
```

## Parameters

- `credentialIdentity`: The identity of the requested passkey credential.
- `clientDataHash`: Hash of the client data from the passkey authentication challenge.
- `userVerificationPreference`: The relying party’s user verification preference.
- `supportedAlgorithms`: An array of numbers that represent cryptographic signature algorithms the identifying party supports.

## Discussion

The `supportedAlgorithms` parameter is empty for credential assertion requests. For credential registration requests, it contains one or more numbers from the Internet Assigned Numbers Authority (IANA) [Concise Binary Object Representation Object Signing and Encryption (COSE) algorithms registry](https://www.iana.org/assignments/cose/cose.xhtml#algorithms).

## See Also

### Creating passkey credential requests

- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-52txr~4f6425.md) — Initializes a passkey credential request, identifying supported algorithms with constants.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-9hsyv~277550.md) — Initializes a passkey credential request, providing additional passkey assertion data.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-1258o~95e7d1.md) — Initializes a passkey credential request, providing additional passkey registration data.
