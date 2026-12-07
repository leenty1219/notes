---
title: "requestedOperation"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/requestedoperation
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/requestedoperation
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# requestedOperation

*Instance Property*

The operation for the extension to execute.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
var requestedOperation: ASAuthorizationProviderAuthorizationOperation { get }
```

## See Also

### Parsing the Request

- [`url`](url.md) — The complete URL of the request, including all components.
- [`httpHeaders`](httpheaders.md) — The HTTP headers of the request.
- [`httpBody`](httpbody.md) — The HTTP body of the request.
- [`realm`](realm.md) — The realm to which the request applies.
- [`ASAuthorizationProviderAuthorizationOperation`](../asauthorizationproviderauthorizationoperation.md) — A type that represents an authorization operation.
- [`authorizationOptions`](authorizationoptions.md) — A collection of options associated with the request.
