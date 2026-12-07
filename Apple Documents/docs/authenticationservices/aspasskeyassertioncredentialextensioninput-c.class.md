---
title: "ASPasskeyAssertionCredentialExtensionInput"
path: /documentation/authenticationservices/aspasskeyassertioncredentialextensioninput-c.class
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredentialextensioninput-c.class
kind: class
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASPasskeyAssertionCredentialExtensionInput

*Class*

A type that encapsulates input for various WebAuthn extensions during passkey assertion.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@interface ASPasskeyAssertionCredentialExtensionInput : NSObject
```

## Topics

### Inputs

- [`largeBlob`](aspasskeyassertioncredentialextensioninput-c.class/largeblob.md) — Input for the WebAuthn large binary object extension in passkey assertion requests.
- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionInput`](asauthorizationpublickeycredentiallargeblobassertioninput-c.class.md) — A type that represents input for the binary large object extension in passkey assertion requests.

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
- [`registrationExtensionInput`](aspasskeycredentialrequest/registrationextensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyRegistrationCredentialExtensionInput`](aspasskeyregistrationcredentialextensioninput-c.class.md) — A type that encapsulates input for various WebAuthn extensions during passkey registration.
