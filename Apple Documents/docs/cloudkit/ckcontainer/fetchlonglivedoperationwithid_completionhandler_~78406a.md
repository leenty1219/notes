---
title: "fetchLongLivedOperationWithID:completionHandler:"
path: /documentation/cloudkit/ckcontainer/fetchlonglivedoperationwithid:completionhandler:
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/fetchlonglivedoperationwithid:completionhandler:
kind: method
module: CloudKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# fetchLongLivedOperationWithID:completionHandler:

*Instance Method*

Fetches the long-lived operation for the specified operation ID.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```occ
- (void) fetchLongLivedOperationWithID:(CKOperationID) operationID completionHandler:(void (^)(CKOperation *outstandingOperation, NSError *error)) completionHandler;
```

## Parameters

- `operationID`: The operation’s ID.
- `completionHandler`: The block doesn’t return a value and takes the following parameters:

  - **`outstandingOperation`**: The long-lived operation. If the operation completes, or your app or the system cancels it, this parameter is `nil`.
- **`error`**: An error if a problem occurs, or `nil` if CloudKit successfully retrieves the operation.

## Discussion

A long-lived operation is one that continues to run after the user closes your app. When a long-lived operation completes, the system calls its completion block to notify you.

## See Also

### Fetching Long-Lived Operations

- [`fetchAllLongLivedOperationIDsWithCompletionHandler:`](fetchalllonglivedoperationidswithcompletionhandler_~deff4f.md) — Fetches the IDs of any long-lived operations that are running.
