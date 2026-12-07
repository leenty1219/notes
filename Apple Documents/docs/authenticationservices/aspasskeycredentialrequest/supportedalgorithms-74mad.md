---
title: "supportedAlgorithms"
path: /documentation/authenticationservices/aspasskeycredentialrequest/supportedalgorithms-74mad
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/supportedalgorithms-74mad
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# supportedAlgorithms

*Instance Property*

A list of cryptographic signature algorithms that the relying party supports.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var supportedAlgorithms: [ASCOSEAlgorithmIdentifier] { get }
```

## Discussion

For credential assertion requests, this property is empty.

## See Also

### Viewing passkey challenge information

- [`clientDataHash`](clientdatahash.md) — The hash of the client data for this assertion.
- [`userVerificationPreference`](userverificationpreference.md) — The relying party’s user verification preference.
- [`extensionInput`](extensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyCredentialExtensionInput`](../aspasskeycredentialextensioninput.md) — A type for WebAuthn extension inputs.
