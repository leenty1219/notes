---
title: "initWithInputValues:"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationinput-c.class/initwithinputvalues:
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationinput-c.class/initwithinputvalues:
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# initWithInputValues:

*Instance Method*

Initializes a registration input object with inputs for the PRF extension to evaluate if the new passkey supports the extension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
- (instancetype) initWithInputValues:(ASAuthorizationPublicKeyCredentialPRFAssertionInputValues *) inputValues;
```

## Parameters

- `inputValues`: The inputs to use for generating the PRF.
