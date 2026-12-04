---
title: "ASPasskeyRegistrationCredentialExtensionInput"
path: /documentation/authenticationservices/aspasskeyregistrationcredentialextensioninput-c.class
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredentialextensioninput-c.class
kind: class
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASPasskeyRegistrationCredentialExtensionInput

*Class*

A type that encapsulates input for various WebAuthn extensions during passkey registration.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@interface ASPasskeyRegistrationCredentialExtensionInput : NSObject
```

## Topics

### Inputs

- [`largeBlob`](aspasskeyregistrationcredentialextensioninput-c.class/largeblob.md) — Input for the large binary object extension in passkey registration requests.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Viewing passkey challenge information

- [`clientDataHash`](aspasskeycredentialrequest/clientdatahash.md) — The hash of the client data for this assertion.
- [`userVerificationPreference`](aspasskeycredentialrequest/userverificationpreference.md) — The relying party’s user verification preference.
- [`supportedAlgorithms`](aspasskeycredentialrequest/supportedalgorithms-27z68.md) — A list of cryptographic signature algorithms that the relying party supports.
- [`assertionExtensionInput`](aspasskeycredentialrequest/assertionextensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyAssertionCredentialExtensionInput`](aspasskeyassertioncredentialextensioninput-c.class.md) — A type that encapsulates input for various WebAuthn extensions during passkey assertion.
- [`registrationExtensionInput`](aspasskeycredentialrequest/registrationextensioninput.md) — An input for WebAuthn extensions.
