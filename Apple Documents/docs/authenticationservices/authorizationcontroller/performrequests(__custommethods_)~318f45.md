---
title: "performRequests(_:customMethods:)"
path: /documentation/authenticationservices/authorizationcontroller/performrequests(_:custommethods:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performrequests(_:custommethods:)
kind: method
module: AuthenticationServices
platforms: "tvOS 16.4+"
---

# performRequests(_:customMethods:)

*Instance Method*

Performs an authorization request from the provided array using a custom authorization method.

**Availability:** tvOS 16.4+

```swift
@MainActor func performRequests(_ requests: [ASAuthorizationRequest], customMethods: [ASAuthorizationCustomMethod]) async throws -> ASAuthorizationResult
```

## Parameters

- `requests`: An array of supported authorization requests.
- `customMethods`: An array of custom authorization methods to display in the system authorization UI. For more information, see [`ASAuthorizationCustomMethod`](../asauthorizationcustommethod.md).

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## Discussion

The framework checks each authorization request in the array against the credentials available on the person’s device; the more credential types your app supports, the more options a person can choose from.

If the return value is [`ASAuthorizationResult.customMethod(_:)`](../asauthorizationresult/custommethod(__)~4f9e05.md), use the case’s associated value to access the chosen authorization method.

## See Also

### Performing requests

- [`performRequest(_:)`](performrequest(__)~3da5df.md) — Performs the specified authorization request.
- [`performRequests(_:)`](performrequests(__)~582225.md) — Performs an authorization request from the provided array.
- [`performRequest(_:options:)`](performrequest(__options_)~ff3a19.md) — Performs the specified authorization request with explicit options.
- [`performRequests(_:options:)`](performrequests(__options_)~caee4d.md) — Performs an authorization request, with explicit options, from the provided array.
- [`performRequest(_:customMethods:)`](performrequest(__custommethods_)~a3781c.md) — Performs the authorization request using a custom authorization method.
