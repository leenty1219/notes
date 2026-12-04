---
title: "fetchAllLongLivedOperationIDsWithCompletionHandler:"
path: /documentation/cloudkit/ckcontainer/fetchalllonglivedoperationidswithcompletionhandler:
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/fetchalllonglivedoperationidswithcompletionhandler:
kind: method
module: CloudKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# fetchAllLongLivedOperationIDsWithCompletionHandler:

*Instance Method*

Fetches the IDs of any long-lived operations that are running.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```occ
- (void) fetchAllLongLivedOperationIDsWithCompletionHandler:(void (^)(NSArray<NSString *> *outstandingOperationIDs, NSError *error)) completionHandler;
```

## Parameters

- `completionHandler`: The block doesn’t return a value and takes the following parameters:

  - **`outstandingOperationsByIDs`**: The IDs of all of the long-lived operations that are running.
- **`error`**: An error if a problem occurs, or `nil` if CloudKit successfully retrieves the IDs.

## Discussion

A long-lived operation is one that continues to run after the user closes the app. When a long-lived operation completes, or your app or the system cancels it, it’s no longer active and CloudKit doesn’t include its ID in `outstandingOperationsByIDs`. An operation is complete when the system calls its completion handler.

Use the [`fetchLongLivedOperationWithID:completionHandler:`](fetchlonglivedoperationwithid_completionhandler_~78406a.md) method to fetch the operation for a specific ID.

## See Also

### Fetching Long-Lived Operations

- [`fetchLongLivedOperationWithID:completionHandler:`](fetchlonglivedoperationwithid_completionhandler_~78406a.md) — Fetches the long-lived operation for the specified operation ID.
