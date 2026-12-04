---
title: "NSBinaryStoreSecureDecodingClasses"
path: /documentation/coredata/nsbinarystoresecuredecodingclasses
url: https://developer.apple.com/documentation/coredata/nsbinarystoresecuredecodingclasses
kind: var
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSBinaryStoreSecureDecodingClasses

*Global Variable*

An additional set of classes to use while decoding a binary store.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
let NSBinaryStoreSecureDecodingClasses: String
```

## Discussion

This option is preferable to using [`NSBinaryStoreInsecureDecodingCompatibilityOption`](nsbinarystoreinsecuredecodingcompatibilityoption.md).

## See Also

### Persistent Store Metadata Keys

- [`NSBinaryStoreInsecureDecodingCompatibilityOption`](nsbinarystoreinsecuredecodingcompatibilityoption.md) — A flag that indicates Core Data decodes the binary store insecurely.
- [`NSPersistentStoreRemoteChangeNotificationPostOptionKey`](nspersistentstoreremotechangenotificationpostoptionkey.md) — A key that indicates a persistent store posts a remote change notification for every write to the store, including writes by other processes.
- [`NSPersistentStoreModelVersionChecksumKey`](nspersistentstoremodelversionchecksumkey.md)
