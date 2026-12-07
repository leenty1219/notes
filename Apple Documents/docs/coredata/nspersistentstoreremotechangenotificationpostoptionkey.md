---
title: "NSPersistentStoreRemoteChangeNotificationPostOptionKey"
path: /documentation/coredata/nspersistentstoreremotechangenotificationpostoptionkey
url: https://developer.apple.com/documentation/coredata/nspersistentstoreremotechangenotificationpostoptionkey
kind: var
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSPersistentStoreRemoteChangeNotificationPostOptionKey

*Global Variable*

A key that indicates a persistent store posts a remote change notification for every write to the store, including writes by other processes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let NSPersistentStoreRemoteChangeNotificationPostOptionKey: String
```

## Mentioned in

- [Consuming relevant store changes](consuming-relevant-store-changes.md)

## See Also

### Persistent Store Metadata Keys

- [`NSBinaryStoreInsecureDecodingCompatibilityOption`](nsbinarystoreinsecuredecodingcompatibilityoption.md) — A flag that indicates Core Data decodes the binary store insecurely.
- [`NSBinaryStoreSecureDecodingClasses`](nsbinarystoresecuredecodingclasses.md) — An additional set of classes to use while decoding a binary store.
- [`NSPersistentStoreModelVersionChecksumKey`](nspersistentstoremodelversionchecksumkey.md)
