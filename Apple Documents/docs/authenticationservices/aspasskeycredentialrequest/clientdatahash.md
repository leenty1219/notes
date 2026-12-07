---
title: "clientDataHash"
path: /documentation/authenticationservices/aspasskeycredentialrequest/clientdatahash
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/clientdatahash
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# clientDataHash

*Instance Property*

The hash of the client data for this assertion.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var clientDataHash: Data { get }
```

## Discussion

Use the client data hash for both registration and assertion challenges.

## See Also

### Viewing passkey challenge information

- [`userVerificationPreference`](userverificationpreference.md) — The relying party’s user verification preference.
- [`supportedAlgorithms`](supportedalgorithms-74mad.md) — A list of cryptographic signature algorithms that the relying party supports.
- [`extensionInput`](extensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyCredentialExtensionInput`](../aspasskeycredentialextensioninput.md) — A type for WebAuthn extension inputs.
