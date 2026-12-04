---
title: "authenticatedContext"
path: /documentation/authenticationservices/asauthorizationwebbrowserexternallyauthenticatablerequest/authenticatedcontext
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserexternallyauthenticatablerequest/authenticatedcontext
kind: property
module: Authentication Services
platforms: "macOS 13.3+"
---

# authenticatedContext

*Instance Property*

The local authentication context for the authorization.

**Availability:** macOS 13.3+

```swift
var authenticatedContext: LAContext? { get set }
```

## Discussion

Ensure the person authenticates, for example using FaceID, before accessing their credentials.
