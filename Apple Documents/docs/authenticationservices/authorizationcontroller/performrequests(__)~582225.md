---
title: "performRequests(_:)"
path: /documentation/authenticationservices/authorizationcontroller/performrequests(_:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performrequests(_:)
kind: method
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# performRequests(_:)

*Instance Method*

Performs an authorization request from the provided array.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
@MainActor func performRequests(_ requests: [ASAuthorizationRequest]) async throws -> ASAuthorizationResult
```

## Parameters

- `requests`: An array of supported authorization requests.

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## Discussion

The framework checks each authorization request in the array against the credentials available on the person’s device; the more credential types your app supports, the more options a person can choose from.

## See Also

### Performing requests

- [`performRequest(_:)`](performrequest(__)~3da5df.md) — Performs the specified authorization request.
- [`performRequest(_:options:)`](performrequest(__options_)~ff3a19.md) — Performs the specified authorization request with explicit options.
- [`performRequests(_:options:)`](performrequests(__options_)~caee4d.md) — Performs an authorization request, with explicit options, from the provided array.
- [`performRequest(_:customMethods:)`](performrequest(__custommethods_)~a3781c.md) — Performs the authorization request using a custom authorization method.
- [`performRequests(_:customMethods:)`](performrequests(__custommethods_)~318f45.md) — Performs an authorization request from the provided array using a custom authorization method.
