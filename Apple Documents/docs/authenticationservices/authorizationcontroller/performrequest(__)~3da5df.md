---
title: "performRequest(_:)"
path: /documentation/authenticationservices/authorizationcontroller/performrequest(_:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performrequest(_:)
kind: method
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# performRequest(_:)

*Instance Method*

Performs the specified authorization request.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
@MainActor func performRequest(_ request: ASAuthorizationRequest) async throws -> ASAuthorizationResult
```

## Parameters

- `request`: The authorization request to perform.

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## See Also

### Performing requests

- [`performRequests(_:)`](performrequests(__)~582225.md) — Performs an authorization request from the provided array.
- [`performRequest(_:options:)`](performrequest(__options_)~ff3a19.md) — Performs the specified authorization request with explicit options.
- [`performRequests(_:options:)`](performrequests(__options_)~caee4d.md) — Performs an authorization request, with explicit options, from the provided array.
- [`performRequest(_:customMethods:)`](performrequest(__custommethods_)~a3781c.md) — Performs the authorization request using a custom authorization method.
- [`performRequests(_:customMethods:)`](performrequests(__custommethods_)~318f45.md) — Performs an authorization request from the provided array using a custom authorization method.
