---
title: "performRequest(_:customMethods:)"
path: /documentation/authenticationservices/authorizationcontroller/performrequest(_:custommethods:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performrequest(_:custommethods:)
kind: method
module: AuthenticationServices
platforms: "tvOS 16.4+"
---

# performRequest(_:customMethods:)

*Instance Method*

Performs the authorization request using a custom authorization method.

**Availability:** tvOS 16.4+

```swift
@MainActor func performRequest(_ request: ASAuthorizationRequest, customMethods: [ASAuthorizationCustomMethod]) async throws -> ASAuthorizationResult
```

## Parameters

- `request`: The authorization request to perform.
- `customMethods`: An array of custom authorization methods to display in the system authorization UI. For more information, see [`ASAuthorizationCustomMethod`](../asauthorizationcustommethod.md).

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## Discussion

If the return value is [`ASAuthorizationResult.customMethod(_:)`](../asauthorizationresult/custommethod(__)~4f9e05.md), use the case’s associated value to access the chosen authorization method.

## See Also

### Performing requests

- [`performRequest(_:)`](performrequest(__)~3da5df.md) — Performs the specified authorization request.
- [`performRequests(_:)`](performrequests(__)~582225.md) — Performs an authorization request from the provided array.
- [`performRequest(_:options:)`](performrequest(__options_)~ff3a19.md) — Performs the specified authorization request with explicit options.
- [`performRequests(_:options:)`](performrequests(__options_)~caee4d.md) — Performs an authorization request, with explicit options, from the provided array.
- [`performRequests(_:customMethods:)`](performrequests(__custommethods_)~318f45.md) — Performs an authorization request from the provided array using a custom authorization method.
