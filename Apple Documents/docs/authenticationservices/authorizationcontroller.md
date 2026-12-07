---
title: "AuthorizationController"
path: /documentation/authenticationservices/authorizationcontroller
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller
kind: struct
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# AuthorizationController

*Structure*

A SwiftUI environment value that views use to perform authorization requests.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
@MainActor struct AuthorizationController
```

## Overview

To access an instance of this type, use the SwiftUI [`Environment`](../swiftui/environment.md) property wrapper and specify [`authorizationController`](../swiftui/environmentvalues/authorizationcontroller.md) as the environment value, as the following example shows:

```swift
struct AuthorizationControllerExample: View {
    // Get an instance of AuthorizationController using SwiftUI's @Environment 
    // property wrapper.
    @Environment(\.authorizationController) private var authorizationController

    var body: some View {
        Button("Sign In") {
            Task {
                do {
                    // Create the authorization request.
                    async let request = makeAuthorizationRequest()
                    // Perform the request and await its result.
                    let result = try await authorizationController
                        .performRequest(request)
                    switch result {
                        // Process the request's result.
                    }
                } catch {
                    // Respond to any authorization errors.
                }
            }
        }
    }
}
```

## Topics

### Performing requests

- [`performRequest(_:)`](authorizationcontroller/performrequest(__)~3da5df.md) — Performs the specified authorization request.
- [`performRequests(_:)`](authorizationcontroller/performrequests(__)~582225.md) — Performs an authorization request from the provided array.
- [`performRequest(_:options:)`](authorizationcontroller/performrequest(__options_)~ff3a19.md) — Performs the specified authorization request with explicit options.
- [`performRequests(_:options:)`](authorizationcontroller/performrequests(__options_)~caee4d.md) — Performs an authorization request, with explicit options, from the provided array.
- [`performRequest(_:customMethods:)`](authorizationcontroller/performrequest(__custommethods_)~a3781c.md) — Performs the authorization request using a custom authorization method.
- [`performRequests(_:customMethods:)`](authorizationcontroller/performrequests(__custommethods_)~318f45.md) — Performs an authorization request from the provided array using a custom authorization method.

### Performing assisted requests

- [`performAutoFillAssistedRequest(_:)`](authorizationcontroller/performautofillassistedrequest(__)~0d9baa.md) — Performs an AutoFill-assisted authorization request.
- [`performAutoFillAssistedRequests(_:)`](authorizationcontroller/performautofillassistedrequests(__)~087a83.md) — Performs an AutoFill-assisted authorization request from the provided array.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authorization requests

- [`ASAuthorizationController`](asauthorizationcontroller.md) — A controller that manages authorization requests that a provider creates.
- [`ASAuthorizationResult`](asauthorizationresult.md) — Describes the outcome of a successful authorization request.
