---
title: "userVerificationPreference"
path: /documentation/authenticationservices/aspasskeycredentialrequest/userverificationpreference
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/userverificationpreference
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# userVerificationPreference

*Instance Property*

The relying party’s user verification preference.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var userVerificationPreference: ASAuthorizationPublicKeyCredentialUserVerificationPreference { get set }
```

## See Also

### Viewing passkey challenge information

- [`clientDataHash`](clientdatahash.md) — The hash of the client data for this assertion.
- [`supportedAlgorithms`](supportedalgorithms-74mad.md) — A list of cryptographic signature algorithms that the relying party supports.
- [`extensionInput`](extensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyCredentialExtensionInput`](../aspasskeycredentialextensioninput.md) — A type for WebAuthn extension inputs.
