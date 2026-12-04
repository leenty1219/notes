---
title: "NSUbiquitousKeyValueStoreChangedKeysKey"
path: /documentation/foundation/nsubiquitouskeyvaluestorechangedkeyskey
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestorechangedkeyskey
kind: var
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUbiquitousKeyValueStoreChangedKeysKey

*Global Variable*

A key that indicates which keys changed in the iCloud key-value store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSUbiquitousKeyValueStoreChangedKeysKey: String
```

## Discussion

When the iCloud key-value store changes due to an external source, the system generates a [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) notification. That notification can include this key. The value of this key is an array of strings, each of which contains the name of a key that changed.

## See Also

### Detecting changes to values

- [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) — Posted when the value of one or more keys changes due to incoming data from iCloud.
- [`NSUbiquitousKeyValueStoreChangeReasonKey`](nsubiquitouskeyvaluestorechangereasonkey.md) — A key that indicates the reason why the key-value store changed.
- [`NSUbiquitousKeyValueStoreServerChange`](nsubiquitouskeyvaluestoreserverchange.md) — A constant that indicates a value changed in iCloud.
- [`NSUbiquitousKeyValueStoreInitialSyncChange`](nsubiquitouskeyvaluestoreinitialsyncchange.md) — A constant that indicates the initial attempt to load keys and values from iCloud is in progress.
- [`NSUbiquitousKeyValueStoreQuotaViolationChange`](nsubiquitouskeyvaluestorequotaviolationchange.md) — A constant that indicates an attempt to write data exceeded the quota limits.
- [`NSUbiquitousKeyValueStoreAccountChange`](nsubiquitouskeyvaluestoreaccountchange.md) — A constant that indicates the current Apple account changed.
