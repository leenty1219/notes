---
title: "requestedScopes"
path: /documentation/authenticationservices/asauthorizationopenidrequest/requestedscopes
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationopenidrequest/requestedscopes
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# requestedScopes

*Instance Property*

The contact information to be requested from the user during authentication.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var requestedScopes: [ASAuthorization.Scope]? { get set }
```

## See Also

### Setting the Scope

- [`ASAuthorization.Scope`](../asauthorization/scope.md) — The kinds of contact information that can be requested from the user.
