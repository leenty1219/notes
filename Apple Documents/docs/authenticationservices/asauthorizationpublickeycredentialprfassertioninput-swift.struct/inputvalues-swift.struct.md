---
title: "ASAuthorizationPublicKeyCredentialPRFAssertionInput.InputValues"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/inputvalues-swift.struct
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/inputvalues-swift.struct
kind: struct
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASAuthorizationPublicKeyCredentialPRFAssertionInput.InputValues

*Structure*

The values to use as inputs to the salts for deriving the symmetric key.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
struct InputValues
```

## Overview

This type is analogous to `AuthenticationExtensionsPRFValues` in the WebAuthn specification.

## Topics

### Initializers

- [`init(saltInput1:saltInput2:)`](inputvalues-swift.struct/init(saltinput1_saltinput2_)~8bbe12.md) — Initializes an input values structure with the given salts.

### Instance Properties

- [`saltInput1`](inputvalues-swift.struct/saltinput1.md) — A salt for the hashing function.
- [`saltInput2`](inputvalues-swift.struct/saltinput2.md) — An optional second salt for the hashing function.

### Type Methods

- [`saltInput1(_:saltInput2:)`](inputvalues-swift.struct/saltinput1(__saltinput2_)~69c644.md) — The inputs for generating the PRF output secrets.
