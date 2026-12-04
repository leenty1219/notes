---
title: "loginUserName"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/loginusername
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/loginusername
kind: property
module: Authentication Services
platforms: "macOS 13.0+ (deprecated 14.0)"
---

# loginUserName

*Instance Property*

The user name to use when authenticating with the identity provider.

**Availability:** macOS 13.0+ (deprecated 14.0)

```swift
var loginUserName: String? { get set }
```

## See Also

### Performing registration

- [`registrationToken`](registrationtoken.md) — The device registration token from the mobile device management profile.
- [`presentRegistrationViewController(completion:)`](presentregistrationviewcontroller(completion_)~2ca532.md) — Requests platform single sign-on to show the extension’s view controller to the user.
- [`saveCertificate(_:keyType:)`](savecertificate(__keytype_)~ae5fac.md) — Saves the provided certificate for the key type.
- [`saveLoginConfiguration(_:)`](saveloginconfiguration(__)~98cd83.md) — Saves or replaces the login configuration.
