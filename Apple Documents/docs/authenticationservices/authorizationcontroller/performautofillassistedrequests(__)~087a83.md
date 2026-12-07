---
title: "performAutoFillAssistedRequests(_:)"
path: /documentation/authenticationservices/authorizationcontroller/performautofillassistedrequests(_:)
url: https://developer.apple.com/documentation/authenticationservices/authorizationcontroller/performautofillassistedrequests(_:)
kind: method
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, visionOS 1.0+"
---

# performAutoFillAssistedRequests(_:)

*Instance Method*

Performs an AutoFill-assisted authorization request from the provided array.

**Availability:** iOS 16.4+, iPadOS 16.4+, visionOS 1.0+

```swift
@MainActor func performAutoFillAssistedRequests(_ requests: [ASAuthorizationRequest]) async throws -> ASAuthorizationResult
```

## Parameters

- `requests`: An array of supported authorization requests.

## Return Value

The request’s outcome. For more information, see [`ASAuthorizationResult`](../asauthorizationresult.md).

## Discussion

To perform AutoFill-assisted authorization requests, add the appropriate [`textContentType(_:)`](../../swiftui/view/textcontenttype(__)-ufdv~69edb3.md) to any sign-in related fields, such as those for usernames and passwords:

```swift
TextField("Username", text: $username)
    .textContentType(.username)
```

Then use [`task(name:priority:file:line:_:)`](../../swiftui/view/task(name_priority_file_line___)~ee1699.md) or [`task(id:name:priority:file:line:_:)`](../../swiftui/view/task(id_name_priority_file_line___)~34ce1e.md) to perform the requests when the view appears:

```swift
.task {
    // Create the authorization requests.
    async let requests = makeAutoFillAuthorizationRequests()
    // Perform the request and await its result.
    let result = try await authorizationController
        .performAutoFillAssistedRequests(requests)
    switch result {
        // Process the request's result.
    }
}
```

## See Also

### Performing assisted requests

- [`performAutoFillAssistedRequest(_:)`](performautofillassistedrequest(__)~0d9baa.md) — Performs an AutoFill-assisted authorization request.
