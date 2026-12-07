---
title: "quotaExceeded"
path: /documentation/cloudkit/ckerror/quotaexceeded
url: https://developer.apple.com/documentation/cloudkit/ckerror/quotaexceeded
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# quotaExceeded

*Type Property*

An error that occurs when saving a record exceeds the user’s storage quota.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
static var quotaExceeded: CKError.Code { get }
```

## Discussion

**In the public database**: Your app’s container doesn’t have enough storage. Individual users can’t do anything about this, but you can go to the CloudKit Dashboard to view and manage your container’s storage.

**In the private database**: The user doesn’t have enough iCloud storage. Prompt the user to go to iCloud settings to manage their storage.

**In the shared database**: The owner of the shared record zone doesn’t have enough iCloud storage. The user can’t do anything about this, but can contact the owner about upgrading their storage or cleaning up their iCloud account.

## See Also

### Getting Error Codes

- [`accountTemporarilyUnavailable`](accounttemporarilyunavailable.md) — An error that occurs when the user’s iCloud account is temporarily unavailable.
- [`alreadyShared`](alreadyshared.md) — An error that occurs when CloudKit attempts to share a record with an existing share.
- [`assetFileModified`](assetfilemodified.md) — An error that occurs when the system modifies an asset while saving it.
- [`assetFileNotFound`](assetfilenotfound.md) — An error that occurs when the system can’t find the specified asset.
- [`assetNotAvailable`](assetnotavailable.md) — An error that occurs when the system can’t access the specified asset.
- [`badContainer`](badcontainer.md) — An error that occurs when you use an unknown or unauthorized container.
- [`badDatabase`](baddatabase.md) — An error that occurs when the operation can’t complete for the specified database.
- [`batchRequestFailed`](batchrequestfailed.md) — An error that occurs when the system rejects the entire batch of changes.
- [`changeTokenExpired`](changetokenexpired.md) — An error that occurs when the change token expires.
- [`constraintViolation`](constraintviolation.md) — An error that occurs when the server rejects the request because of a unique constraint violation.
- [`incompatibleVersion`](incompatibleversion.md) — An error that occurs when the current app version is older than the oldest allowed version.
- [`internalError`](internalerror.md) — A nonrecoverable error that CloudKit encounters.
- [`invalidArguments`](invalidarguments.md) — An error that occurs when the request contains invalid information.
- [`limitExceeded`](limitexceeded.md) — An error that occurs when a request’s size exceeds the limit.
- [`managedAccountRestricted`](managedaccountrestricted.md) — An error that occurs when CloudKit rejects a request due to a managed-account restriction.
