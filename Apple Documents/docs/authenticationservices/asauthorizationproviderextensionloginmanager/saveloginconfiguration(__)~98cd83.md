---
title: "saveLoginConfiguration(_:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/saveloginconfiguration(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/saveloginconfiguration(_:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# saveLoginConfiguration(_:)

*Instance Method*

Saves or replaces the login configuration.

**Availability:** macOS 13.0+

```swift
func saveLoginConfiguration(_ loginConfiguration: ASAuthorizationProviderExtensionLoginConfiguration) throws
```

## Parameters

- `loginConfiguration`: The login configuration to save or replace.

## See Also

### Performing registration

- [`loginUserName`](loginusername.md) — The user name to use when authenticating with the identity provider. *(deprecated)*
- [`registrationToken`](registrationtoken.md) — The device registration token from the mobile device management profile.
- [`presentRegistrationViewController(completion:)`](presentregistrationviewcontroller(completion_)~2ca532.md) — Requests platform single sign-on to show the extension’s view controller to the user.
- [`saveCertificate(_:keyType:)`](savecertificate(__keytype_)~ae5fac.md) — Saves the provided certificate for the key type.
