---
title: "NSUbiquitousKeyValueStoreAccountChange"
path: /documentation/foundation/nsubiquitouskeyvaluestoreaccountchange
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestoreaccountchange
kind: var
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUbiquitousKeyValueStoreAccountChange

*Global Variable*

A constant that indicates the current Apple account changed.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSUbiquitousKeyValueStoreAccountChange: Int { get }
```

## Discussion

When someone changes the Apple account of the current device, the system removes any previous iCloud data and replaces it with data from the new account. Use the new data to configure your app.

## See Also

### Detecting changes to values

- [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) — Posted when the value of one or more keys changes due to incoming data from iCloud.
- [`NSUbiquitousKeyValueStoreChangeReasonKey`](nsubiquitouskeyvaluestorechangereasonkey.md) — A key that indicates the reason why the key-value store changed.
- [`NSUbiquitousKeyValueStoreChangedKeysKey`](nsubiquitouskeyvaluestorechangedkeyskey.md) — A key that indicates which keys changed in the iCloud key-value store.
- [`NSUbiquitousKeyValueStoreServerChange`](nsubiquitouskeyvaluestoreserverchange.md) — A constant that indicates a value changed in iCloud.
- [`NSUbiquitousKeyValueStoreInitialSyncChange`](nsubiquitouskeyvaluestoreinitialsyncchange.md) — A constant that indicates the initial attempt to load keys and values from iCloud is in progress.
- [`NSUbiquitousKeyValueStoreQuotaViolationChange`](nsubiquitouskeyvaluestorequotaviolationchange.md) — A constant that indicates an attempt to write data exceeded the quota limits.
