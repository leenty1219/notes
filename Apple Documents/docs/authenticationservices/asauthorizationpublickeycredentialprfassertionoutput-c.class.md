---
title: "ASAuthorizationPublicKeyCredentialPRFAssertionOutput"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertionoutput-c.class
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertionoutput-c.class
kind: class
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASAuthorizationPublicKeyCredentialPRFAssertionOutput

*Class*

A type to represent outputs of the web authentication PRF extension, when requesting them during an assertion.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@interface ASAuthorizationPublicKeyCredentialPRFAssertionOutput : NSObject
```

## Overview

This object represents one or two `SymmetricKey` keys that are available anywhere the passkey is available for use. These are general purpose keys that you can use for application-specific needs, such as encryption of user data.

Don’t store or export these keys. Derive these keys only as the result of an assertion operation, and then discard them when the operation finishes.

## Topics

### Accessing symmetric keys

- [`first`](asauthorizationpublickeycredentialprfassertionoutput-c.class/first.md) — A symmetric key that’s unique to the passkey and derives from the first input.
- [`second`](asauthorizationpublickeycredentialprfassertionoutput-c.class/second.md) — A second symmetric key that’s unique to the passkey, and derives from the second input, if specified.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.
