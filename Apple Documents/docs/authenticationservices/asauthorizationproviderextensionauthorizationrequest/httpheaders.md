---
title: "httpHeaders"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/httpheaders
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/httpheaders
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# httpHeaders

*Instance Property*

The HTTP headers of the request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
var httpHeaders: [String : String] { get }
```

## See Also

### Parsing the Request

- [`url`](url.md) — The complete URL of the request, including all components.
- [`httpBody`](httpbody.md) — The HTTP body of the request.
- [`realm`](realm.md) — The realm to which the request applies.
- [`requestedOperation`](requestedoperation.md) — The operation for the extension to execute.
- [`ASAuthorizationProviderAuthorizationOperation`](../asauthorizationproviderauthorizationoperation.md) — A type that represents an authorization operation.
- [`authorizationOptions`](authorizationoptions.md) — A collection of options associated with the request.
