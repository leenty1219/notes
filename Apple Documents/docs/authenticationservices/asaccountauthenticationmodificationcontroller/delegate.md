---
title: "delegate"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontroller/delegate
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontroller/delegate
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

An object that receives notifications about the request’s status.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
weak var delegate: (any ASAccountAuthenticationModificationControllerDelegate)? { get set }
```

## See Also

### Configuring Requests

- [`presentationContextProvider`](presentationcontextprovider.md) — An object that provides a presentation context for the account modification request’s user interface.
