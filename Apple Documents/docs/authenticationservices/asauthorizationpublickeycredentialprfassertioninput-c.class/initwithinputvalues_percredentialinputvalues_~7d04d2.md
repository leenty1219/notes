---
title: "initWithInputValues:perCredentialInputValues:"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-c.class/initwithinputvalues:percredentialinputvalues:
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-c.class/initwithinputvalues:percredentialinputvalues:
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# initWithInputValues:perCredentialInputValues:

*Instance Method*

Initializes the inputs for the PRF extension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
- (instancetype) initWithInputValues:(ASAuthorizationPublicKeyCredentialPRFAssertionInputValues *) inputValues perCredentialInputValues:(NSDictionary<NSData *,ASAuthorizationPublicKeyCredentialPRFAssertionInputValues *> *) perCredentialInputValues;
```

## Parameters

- `inputValues`: The default inputs to use for generating the PRF.
- `perCredentialInputValues`: This optional dictionary maps `credentialID` values to alternate input values. If the user selects a passkey with a `credentialID` that matches one of these keys, the extension uses the corresponding input values instead of those from the first argument. When specifying a nonempty value here, the request uses `allowedCredentials`.
