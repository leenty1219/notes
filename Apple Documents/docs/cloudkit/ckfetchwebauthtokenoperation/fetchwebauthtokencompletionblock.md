---
title: "fetchWebAuthTokenCompletionBlock"
path: /documentation/cloudkit/ckfetchwebauthtokenoperation/fetchwebauthtokencompletionblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchwebauthtokenoperation/fetchwebauthtokencompletionblock
kind: property
module: CloudKit
platforms: "iOS 9.2+ (deprecated 15.0), iPadOS 9.2+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.11+ (deprecated 12.0), tvOS 9.1+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)"
---

# fetchWebAuthTokenCompletionBlock

*Instance Property*

The block to execute when the operation finishes.

**Availability:** iOS 9.2+ (deprecated 15.0), iPadOS 9.2+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.11+ (deprecated 12.0), tvOS 9.1+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)

```swift
var fetchWebAuthTokenCompletionBlock: ((String?, (any Error)?) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameters:

- If the operation is successful, the web authentication token; otherwise, `nil`.
- An error that contains information about a problem, or `nil` if the system successfully fetches the token.

The operation executes this closure only once. You must provide a closure capable of executing on a background thread, so any tasks that require access to the main thread must dispatch accordingly.

## See Also

### Managing the Operation’s Configuration

- [`apiToken`](apitoken.md) — The API token that allows access to an app’s container.
