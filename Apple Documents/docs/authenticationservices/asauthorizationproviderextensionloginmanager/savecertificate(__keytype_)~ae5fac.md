---
title: "saveCertificate(_:keyType:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/savecertificate(_:keytype:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/savecertificate(_:keytype:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# saveCertificate(_:keyType:)

*Instance Method*

Saves the provided certificate for the key type.

**Availability:** macOS 13.0+

```swift
func saveCertificate(_ certificate: SecCertificate, keyType: ASAuthorizationProviderExtensionKeyType)
```

## Parameters

- `certificate`: The certificate to save.
- `keyType`: The key type for the certificate.

## Mentioned in

- [Supporting key requests and key exchange requests](../supporting-key-requests-and-key-exchange-requests.md)
- [Creating a refresh request](../creating-a-refresh-request.md)
- [Creating and validating a login request](../creating-and-validating-a-login-request.md)

## See Also

### Performing registration

- [`loginUserName`](loginusername.md) — The user name to use when authenticating with the identity provider. *(deprecated)*
- [`registrationToken`](registrationtoken.md) — The device registration token from the mobile device management profile.
- [`presentRegistrationViewController(completion:)`](presentregistrationviewcontroller(completion_)~2ca532.md) — Requests platform single sign-on to show the extension’s view controller to the user.
- [`saveLoginConfiguration(_:)`](saveloginconfiguration(__)~98cd83.md) — Saves or replaces the login configuration.
