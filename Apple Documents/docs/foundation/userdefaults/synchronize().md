---
title: "synchronize()"
path: /documentation/foundation/userdefaults/synchronize()
url: https://developer.apple.com/documentation/foundation/userdefaults/synchronize()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# synchronize()

*Instance Method*

Waits for any pending asynchronous updates to the defaults database and returns; this method is unnecessary and shouldn’t be used.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func synchronize() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the data was saved successfully to disk, otherwise [`false`](../../swift/false.md).

## See Also

### Related Documentation

- [`removePersistentDomain(forName:)`](removepersistentdomain(forname_)~012b0e.md) — Removes the keys and values from the specified persistent domain.
- [`persistentDomain(forName:)`](persistentdomain(forname_)~ba4f05.md) — Retrieves the settings from the specified persistent domain.
- [`setPersistentDomain(_:forName:)`](setpersistentdomain(__forname_)~2abbd9.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.

### Deprecated

- [`init(user:)`](init(user_)~d75773.md) — Creates a user defaults object initialized with the defaults for the specified user account. *(deprecated)*
- [`resetStandardUserDefaults()`](resetstandarduserdefaults().md) — This method has no effect and shouldn’t be used.
- [`persistentDomainNames()`](persistentdomainnames().md) — Returns an array of the current persistent domain names. *(deprecated)*
- [`completedInitialCloudSyncNotification`](completedinitialcloudsyncnotification.md) — Posted when ubiquitous defaults finish downloading data, either the first time a device is connected to an iCloud account or when a user switches their primary iCloud account. *(deprecated)*
- [`didChangeCloudAccountsNotification`](didchangecloudaccountsnotification.md) — Posted when the user changes the primary iCloud account. *(deprecated)*
- [`noCloudAccountNotification`](nocloudaccountnotification.md) — Posted when a cloud default is set, but no iCloud user is logged in. *(deprecated)*
- [Language-Dependent Information Constants](../language-dependent-information-constants.md) — These constants are deprecated and shouldn’t be used.
