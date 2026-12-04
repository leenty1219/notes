---
title: "performAutoFillAssistedRequest(_:)"
path: /documentation/authenticationservices/authorizationcontroller/performautofillassistedrequest(_:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performautofillassistedrequest(_:)
kind: method
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, visionOS 1.0+"
---

# performAutoFillAssistedRequest(_:)

*Instance Method*

Performs an AutoFill-assisted authorization request.

**Availability:** iOS 16.4+, iPadOS 16.4+, visionOS 1.0+

```swift
@MainActor func performAutoFillAssistedRequest(_ request: ASAuthorizationRequest) async throws -> ASAuthorizationResult
```

## Parameters

- `request`: The authorization request to perform.

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## Discussion

To perform AutoFill-assisted authorization requests, add the appropriate [`textContentType(_:)`](../../swiftui/view/textcontenttype(__)-ufdv~69edb3.md) to any sign-in related fields, such as those for usernames and passwords:

```swift
TextField("Username", text: $username)
    .textContentType(.username)
```

Then use [`task(name:priority:file:line:_:)`](../../swiftui/view/task(name_priority_file_line___)~ee1699.md) or [`task(id:name:priority:file:line:_:)`](../../swiftui/view/task(id_name_priority_file_line___)~34ce1e.md) to perform the request when the view appears:

```swift
.task {
    // Create the authorization request.
    async let request = makeAutoFillAuthorizationRequest()
    // Perform the request and await its result.
    let result = try await authorizationController
        .performAutoFillAssistedRequest(request)
    switch result {
        // Process the request's result.
    }
}
```

## See Also

### Performing assisted requests

- [`performAutoFillAssistedRequests(_:)`](performautofillassistedrequests(__)~087a83.md) — Performs an AutoFill-assisted authorization request from the provided array.
