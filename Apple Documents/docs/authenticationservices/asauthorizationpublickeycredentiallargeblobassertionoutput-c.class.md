---
title: "ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput"
path: /documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobassertionoutput-c.class
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobassertionoutput-c.class
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput

*Class*

A type to represent the output of the requested large binary object operation, which returns in a passkey sign-in response.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
@interface ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput : NSObject
```

## Overview

For a read operation, this type contains the saved blob, if one is present and the read succeeds. For a write operation, this type indicates whether the write succeeds.

## Topics

### Inspecting the result

- [`didWrite`](asauthorizationpublickeycredentiallargeblobassertionoutput-c.class/didwrite.md) — A Boolean value that indicates whether a write operation for a large binary object succeeds.
- [`readData`](asauthorizationpublickeycredentiallargeblobassertionoutput-c.class/readdata.md) — Data the system reads from the large binary object.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Inspecting properties

- [`largeBlobAssertionOutput`](aspasskeyassertioncredentialextensionoutput-c.class/largeblobassertionoutput.md) — The output for a large binary object operation during passkey assertion.
