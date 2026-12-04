---
title: "resetStandardUserDefaults()"
path: /documentation/foundation/userdefaults/resetstandarduserdefaults()
url: https://developer.apple.com/documentation/foundation/userdefaults/resetstandarduserdefaults()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resetStandardUserDefaults()

*Type Method*

This method has no effect and shouldn’t be used.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func resetStandardUserDefaults()
```

## See Also

### Deprecated

- [`init(user:)`](init(user_)~d75773.md) — Creates a user defaults object initialized with the defaults for the specified user account. *(deprecated)*
- [`synchronize()`](synchronize().md) — Waits for any pending asynchronous updates to the defaults database and returns; this method is unnecessary and shouldn’t be used.
- [`persistentDomainNames()`](persistentdomainnames().md) — Returns an array of the current persistent domain names. *(deprecated)*
- [`completedInitialCloudSyncNotification`](completedinitialcloudsyncnotification.md) — Posted when ubiquitous defaults finish downloading data, either the first time a device is connected to an iCloud account or when a user switches their primary iCloud account. *(deprecated)*
- [`didChangeCloudAccountsNotification`](didchangecloudaccountsnotification.md) — Posted when the user changes the primary iCloud account. *(deprecated)*
- [`noCloudAccountNotification`](nocloudaccountnotification.md) — Posted when a cloud default is set, but no iCloud user is logged in. *(deprecated)*
- [Language-Dependent Information Constants](../language-dependent-information-constants.md) — These constants are deprecated and shouldn’t be used.
