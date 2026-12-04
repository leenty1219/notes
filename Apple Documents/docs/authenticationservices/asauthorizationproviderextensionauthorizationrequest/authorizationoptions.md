---
title: "authorizationOptions"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/authorizationoptions
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/authorizationoptions
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# authorizationOptions

*Instance Property*

A collection of options associated with the request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
var authorizationOptions: [AnyHashable : Any] { get }
```

## See Also

### Parsing the Request

- [`url`](url.md) — The complete URL of the request, including all components.
- [`httpHeaders`](httpheaders.md) — The HTTP headers of the request.
- [`httpBody`](httpbody.md) — The HTTP body of the request.
- [`realm`](realm.md) — The realm to which the request applies.
- [`requestedOperation`](requestedoperation.md) — The operation for the extension to execute.
- [`ASAuthorizationProviderAuthorizationOperation`](../asauthorizationproviderauthorizationoperation.md) — A type that represents an authorization operation.
