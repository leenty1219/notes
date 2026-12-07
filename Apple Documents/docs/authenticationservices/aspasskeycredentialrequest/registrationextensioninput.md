---
title: "registrationExtensionInput"
path: /documentation/authenticationservices/aspasskeycredentialrequest/registrationextensioninput
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/registrationextensioninput
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# registrationExtensionInput

*Instance Property*

An input for WebAuthn extensions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@property (nonatomic, readonly, nullable) ASPasskeyRegistrationCredentialExtensionInput * registrationExtensionInput;
```

## See Also

### Viewing passkey challenge information

- [`clientDataHash`](clientdatahash.md) — The hash of the client data for this assertion.
- [`userVerificationPreference`](userverificationpreference.md) — The relying party’s user verification preference.
- [`supportedAlgorithms`](supportedalgorithms-27z68.md) — A list of cryptographic signature algorithms that the relying party supports.
- [`assertionExtensionInput`](assertionextensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyAssertionCredentialExtensionInput`](../aspasskeyassertioncredentialextensioninput-c.class.md) — A type that encapsulates input for various WebAuthn extensions during passkey assertion.
- [`ASPasskeyRegistrationCredentialExtensionInput`](../aspasskeyregistrationcredentialextensioninput-c.class.md) — A type that encapsulates input for various WebAuthn extensions during passkey registration.
