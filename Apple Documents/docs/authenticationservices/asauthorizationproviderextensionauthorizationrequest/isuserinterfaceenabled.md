---
title: "isUserInterfaceEnabled"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/isuserinterfaceenabled
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/isuserinterfaceenabled
kind: property
module: Authentication Services
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, visionOS 1.0+"
---

# isUserInterfaceEnabled

*Instance Property*

Determines if user interface is available for the current request.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, visionOS 1.0+

```swift
var isUserInterfaceEnabled: Bool { get }
```

## Discussion

If this value is `false`, then calls to [`presentAuthorizationViewController(completion:)`](presentauthorizationviewcontroller(completion_)~284def.md) fail and the system cancels the request.

## See Also

### Interacting with the User

- [`presentAuthorizationViewController(completion:)`](presentauthorizationviewcontroller(completion_)~284def.md) — Asks the authorization service to show the extension’s view controller to the user.
