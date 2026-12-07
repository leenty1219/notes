---
title: "ASAuthorizationPublicKeyCredentialLargeBlobAssertionInput"
path: /documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobassertioninput-c.class
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobassertioninput-c.class
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialLargeBlobAssertionInput

*Class*

A type that represents input for the binary large object extension in passkey assertion requests.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
@interface ASAuthorizationPublicKeyCredentialLargeBlobAssertionInput : NSObject
```

## Overview

Use this type during assertion (sign-in) with an existing passkey. An app can specify exactly one operation to perform during the sign-in: Either read the existing saved blob or write a new blob, overwriting the existing one, if applicable. This restriction mirrors the operations available in the WebAuthn specification.

## Topics

### Creating a binary large object input

- [`initWithOperation:`](asauthorizationpublickeycredentiallargeblobassertioninput-c.class/initwithoperation_~1542c5.md) — Creates an assertion input with the specified operation.

### Inspecting properties

- [`dataToWrite`](asauthorizationpublickeycredentiallargeblobassertioninput-c.class/datatowrite.md) — The data to write to the assertion’s binary large object.
- [`operation`](asauthorizationpublickeycredentiallargeblobassertioninput-c.class/operation.md) — The operation to perform.
- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionOperation`](asauthorizationpublickeycredentiallargeblobassertionoperation.md) — A type that represents the operation of the large blob assertion.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Inputs

- [`largeBlob`](aspasskeyassertioncredentialextensioninput-c.class/largeblob.md) — Input for the WebAuthn large binary object extension in passkey assertion requests.
