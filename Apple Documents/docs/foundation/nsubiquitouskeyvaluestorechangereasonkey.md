---
title: "NSUbiquitousKeyValueStoreChangeReasonKey"
path: /documentation/foundation/nsubiquitouskeyvaluestorechangereasonkey
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestorechangereasonkey
kind: var
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUbiquitousKeyValueStoreChangeReasonKey

*Global Variable*

A key that indicates the reason why the key-value store changed.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSUbiquitousKeyValueStoreChangeReasonKey: String
```

## Discussion

When the iCloud key-value store changes due to an external source, the system generates a [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) notification. That notification can include this key. The value of this key is an [`NSNumber`](nsnumber.md) that indicates the reason for the change. Possible values include one of the constants [`NSUbiquitousKeyValueStoreServerChange`](nsubiquitouskeyvaluestoreserverchange.md), [`NSUbiquitousKeyValueStoreInitialSyncChange`](nsubiquitouskeyvaluestoreinitialsyncchange.md), [`NSUbiquitousKeyValueStoreQuotaViolationChange`](nsubiquitouskeyvaluestorequotaviolationchange.md), or [`NSUbiquitousKeyValueStoreAccountChange`](nsubiquitouskeyvaluestoreaccountchange.md).

## See Also

### Detecting changes to values

- [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) — Posted when the value of one or more keys changes due to incoming data from iCloud.
- [`NSUbiquitousKeyValueStoreChangedKeysKey`](nsubiquitouskeyvaluestorechangedkeyskey.md) — A key that indicates which keys changed in the iCloud key-value store.
- [`NSUbiquitousKeyValueStoreServerChange`](nsubiquitouskeyvaluestoreserverchange.md) — A constant that indicates a value changed in iCloud.
- [`NSUbiquitousKeyValueStoreInitialSyncChange`](nsubiquitouskeyvaluestoreinitialsyncchange.md) — A constant that indicates the initial attempt to load keys and values from iCloud is in progress.
- [`NSUbiquitousKeyValueStoreQuotaViolationChange`](nsubiquitouskeyvaluestorequotaviolationchange.md) — A constant that indicates an attempt to write data exceeded the quota limits.
- [`NSUbiquitousKeyValueStoreAccountChange`](nsubiquitouskeyvaluestoreaccountchange.md) — A constant that indicates the current Apple account changed.
