---
title: "presentRegistrationViewController(completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/presentregistrationviewcontroller(completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/presentregistrationviewcontroller(completion:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# presentRegistrationViewController(completion:)

*Instance Method*

Requests platform single sign-on to show the extension’s view controller to the user.

**Availability:** macOS 13.0+

```swift
func presentRegistrationViewController(completion: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: macOS*

```swift
func presentRegistrationViewController() async throws
```
*Platforms: macOS*

## Parameters

- `completion`: A completion handler that the method uses to indicate whether the view controller presents successfully, and the specific error if it doesn’t.

## Mentioned in

- [Registering devices and users](../registering-devices-and-users.md)

## Discussion

This is only valid during registration. If the system can’t show the controller, the completion returns an error.

## See Also

### Performing registration

- [`loginUserName`](loginusername.md) — The user name to use when authenticating with the identity provider. *(deprecated)*
- [`registrationToken`](registrationtoken.md) — The device registration token from the mobile device management profile.
- [`saveCertificate(_:keyType:)`](savecertificate(__keytype_)~ae5fac.md) — Saves the provided certificate for the key type.
- [`saveLoginConfiguration(_:)`](saveloginconfiguration(__)~98cd83.md) — Saves or replaces the login configuration.
