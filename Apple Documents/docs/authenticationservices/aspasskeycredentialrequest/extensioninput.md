---
title: "extensionInput"
path: /documentation/authenticationservices/aspasskeycredentialrequest/extensioninput
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/extensioninput
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# extensionInput

*Instance Property*

An input for WebAuthn extensions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var extensionInput: ASPasskeyCredentialExtensionInput { get }
```

## See Also

### Viewing passkey challenge information

- [`clientDataHash`](clientdatahash.md) — The hash of the client data for this assertion.
- [`userVerificationPreference`](userverificationpreference.md) — The relying party’s user verification preference.
- [`supportedAlgorithms`](supportedalgorithms-74mad.md) — A list of cryptographic signature algorithms that the relying party supports.
- [`ASPasskeyCredentialExtensionInput`](../aspasskeycredentialextensioninput.md) — A type for WebAuthn extension inputs.
