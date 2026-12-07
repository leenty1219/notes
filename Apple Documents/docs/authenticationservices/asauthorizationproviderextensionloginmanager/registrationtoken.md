---
title: "registrationToken"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/registrationtoken
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/registrationtoken
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# registrationToken

*Instance Property*

The device registration token from the mobile device management profile.

**Availability:** macOS 13.0+

```swift
var registrationToken: String? { get }
```

## See Also

### Performing registration

- [`loginUserName`](loginusername.md) — The user name to use when authenticating with the identity provider. *(deprecated)*
- [`presentRegistrationViewController(completion:)`](presentregistrationviewcontroller(completion_)~2ca532.md) — Requests platform single sign-on to show the extension’s view controller to the user.
- [`saveCertificate(_:keyType:)`](savecertificate(__keytype_)~ae5fac.md) — Saves the provided certificate for the key type.
- [`saveLoginConfiguration(_:)`](saveloginconfiguration(__)~98cd83.md) — Saves or replaces the login configuration.
