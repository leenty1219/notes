---
title: "performRequests(_:options:)"
path: /documentation/authenticationservices/authorizationcontroller/performrequests(_:options:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performrequests(_:options:)
kind: method
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, visionOS 1.0+"
---

# performRequests(_:options:)

*Instance Method*

Performs an authorization request, with explicit options, from the provided array.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, visionOS 1.0+

```swift
@MainActor func performRequests(_ requests: [ASAuthorizationRequest], options: ASAuthorizationController.RequestOptions) async throws -> ASAuthorizationResult
```

## Parameters

- `requests`: An array of supported authorization requests.
- `options`: Additional options that customize the request’s behavior. For more information, see [`ASAuthorizationController.RequestOptions`](../asauthorizationcontroller/requestoptions.md).

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## Discussion

The framework checks each authorization request in the array against the credentials available on the person’s device; the more credential types your app supports, the more options a person can choose from.

## See Also

### Performing requests

- [`performRequest(_:)`](performrequest(__)~3da5df.md) — Performs the specified authorization request.
- [`performRequests(_:)`](performrequests(__)~582225.md) — Performs an authorization request from the provided array.
- [`performRequest(_:options:)`](performrequest(__options_)~ff3a19.md) — Performs the specified authorization request with explicit options.
- [`performRequest(_:customMethods:)`](performrequest(__custommethods_)~a3781c.md) — Performs the authorization request using a custom authorization method.
- [`performRequests(_:customMethods:)`](performrequests(__custommethods_)~318f45.md) — Performs an authorization request from the provided array using a custom authorization method.
