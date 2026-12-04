---
title: "ASPasskeyAssertionCredentialExtensionOutput"
path: /documentation/authenticationservices/aspasskeyassertioncredentialextensionoutput-c.class
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredentialextensionoutput-c.class
kind: class
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASPasskeyAssertionCredentialExtensionOutput

*Class*

A class that encapsulates output for various WebAuthn extensions during passkey assertion.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@interface ASPasskeyAssertionCredentialExtensionOutput : NSObject
```

## Topics

### Creating an extension output instance

- [`initWithLargeBlobOutput:`](aspasskeyassertioncredentialextensionoutput-c.class/initwithlargebloboutput_~944aa2.md) — Creates an extension output instance with the given large binary object output.

### Inspecting properties

- [`largeBlobAssertionOutput`](aspasskeyassertioncredentialextensionoutput-c.class/largeblobassertionoutput.md) — The output for a large binary object operation during passkey assertion.
- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput`](asauthorizationpublickeycredentiallargeblobassertionoutput-c.class.md) — A type to represent the output of the requested large binary object operation, which returns in a passkey sign-in response.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Accessing extension output

- [`extensionOutput`](aspasskeyassertioncredential/extensionoutput-46ib3.md) — An output from WebAuthn extensions.
