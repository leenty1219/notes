---
title: "init(user:)"
path: /documentation/foundation/userdefaults/init(user:)
url: https://developer.apple.com/documentation/foundation/userdefaults/init(user:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# init(user:)

*Initializer*

Creates a user defaults object initialized with the defaults for the specified user account.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
convenience init?(user username: String)
```

## Parameters

- `username`: The name of the user account.

## Return Value

An initialized [`UserDefaults`](../userdefaults.md) object whose argument and registration domains are already set up. If the current user does not have access to the specified user account, this method returns `nil`.

## Discussion

This method doesn’t put anything in the search list. Invoke it only if you’ve allocated your own [`UserDefaults`](../userdefaults.md) instance instead of using the shared one.

You do not normally use this method to initialize an instance of [`UserDefaults`](../userdefaults.md). Applications used by a superuser might use this method to update the defaults databases for a number of users. The user who started the application must have appropriate access (read, write, or both) to the defaults database of the new user, or this method returns `nil`.

### Special Considerations

This method was never implemented to do anything except return the defaults for the current user.

## See Also

### Related Documentation

- [`standard`](standard.md) — The shared defaults object for the current app.

### Deprecated

- [`synchronize()`](synchronize().md) — Waits for any pending asynchronous updates to the defaults database and returns; this method is unnecessary and shouldn’t be used.
- [`resetStandardUserDefaults()`](resetstandarduserdefaults().md) — This method has no effect and shouldn’t be used.
- [`persistentDomainNames()`](persistentdomainnames().md) — Returns an array of the current persistent domain names. *(deprecated)*
- [`completedInitialCloudSyncNotification`](completedinitialcloudsyncnotification.md) — Posted when ubiquitous defaults finish downloading data, either the first time a device is connected to an iCloud account or when a user switches their primary iCloud account. *(deprecated)*
- [`didChangeCloudAccountsNotification`](didchangecloudaccountsnotification.md) — Posted when the user changes the primary iCloud account. *(deprecated)*
- [`noCloudAccountNotification`](nocloudaccountnotification.md) — Posted when a cloud default is set, but no iCloud user is logged in. *(deprecated)*
- [Language-Dependent Information Constants](../language-dependent-information-constants.md) — These constants are deprecated and shouldn’t be used.
