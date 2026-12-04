---
title: "noCloudAccountNotification"
path: /documentation/foundation/userdefaults/nocloudaccountnotification
url: https://developer.apple.com/documentation/foundation/userdefaults/nocloudaccountnotification
kind: property
module: Foundation
platforms: "iOS 9.3+ (deprecated 9.3), iPadOS 9.3+ (deprecated 9.3), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# noCloudAccountNotification

*Type Property*

Posted when a cloud default is set, but no iCloud user is logged in.

**Availability:** iOS 9.3+ (deprecated 9.3), iPadOS 9.3+ (deprecated 9.3), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class let noCloudAccountNotification: NSNotification.Name
```

## Discussion

This notification is posted to the default notification center on the main queue.

This notification doesn’t necessarily indicate an error; ubiquitous defaults set when no iCloud user is logged in are uploaded the next time one is available if configured to do so.

## See Also

### Deprecated

- [`init(user:)`](init(user_)~d75773.md) — Creates a user defaults object initialized with the defaults for the specified user account. *(deprecated)*
- [`synchronize()`](synchronize().md) — Waits for any pending asynchronous updates to the defaults database and returns; this method is unnecessary and shouldn’t be used.
- [`resetStandardUserDefaults()`](resetstandarduserdefaults().md) — This method has no effect and shouldn’t be used.
- [`persistentDomainNames()`](persistentdomainnames().md) — Returns an array of the current persistent domain names. *(deprecated)*
- [`completedInitialCloudSyncNotification`](completedinitialcloudsyncnotification.md) — Posted when ubiquitous defaults finish downloading data, either the first time a device is connected to an iCloud account or when a user switches their primary iCloud account. *(deprecated)*
- [`didChangeCloudAccountsNotification`](didchangecloudaccountsnotification.md) — Posted when the user changes the primary iCloud account. *(deprecated)*
- [Language-Dependent Information Constants](../language-dependent-information-constants.md) — These constants are deprecated and shouldn’t be used.
