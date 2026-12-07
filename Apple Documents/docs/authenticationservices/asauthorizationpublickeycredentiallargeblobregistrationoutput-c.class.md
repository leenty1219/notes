---
title: "ASAuthorizationPublicKeyCredentialLargeBlobRegistrationOutput"
path: /documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobregistrationoutput-c.class
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobregistrationoutput-c.class
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialLargeBlobRegistrationOutput

*Class*

The result of the large binary object support check, resulting from a passkey registration response.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
@interface ASAuthorizationPublicKeyCredentialLargeBlobRegistrationOutput : NSObject
```

## Overview

This type indicates whether the passkey provider that manages the passkey supports the `largeBlob` extension. The design of this type mirrors the response in the WebAuthn specification.

## Topics

### Accessing output properties

- [`isSupported`](asauthorizationpublickeycredentiallargeblobregistrationoutput-c.class/issupported.md) — A Boolean value that indicates support for the large binary object extension.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Inspecting properties

- [`largeBlobRegistrationOutput`](aspasskeyregistrationcredentialextensionoutput-c.class/largeblobregistrationoutput.md) — The output for a large binary object operation during passkey registration.
