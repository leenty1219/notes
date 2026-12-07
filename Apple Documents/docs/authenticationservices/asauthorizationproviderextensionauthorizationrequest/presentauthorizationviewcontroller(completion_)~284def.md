---
title: "presentAuthorizationViewController(completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/presentauthorizationviewcontroller(completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/presentauthorizationviewcontroller(completion:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# presentAuthorizationViewController(completion:)

*Instance Method*

Asks the authorization service to show the extension’s view controller to the user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
func presentAuthorizationViewController(completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func presentAuthorizationViewController() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completion`: A completion handler that the method uses to indicate whether the view controller was presented successfully, and the specific error if not.

## Discussion

This is only valid during authentication requests. If the system can’t show the controller, the completion returns an error.

## See Also

### Interacting with the User

- [`isUserInterfaceEnabled`](isuserinterfaceenabled.md) — Determines if user interface is available for the current request.
