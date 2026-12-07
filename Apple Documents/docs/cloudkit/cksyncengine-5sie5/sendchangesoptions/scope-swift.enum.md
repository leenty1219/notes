---
title: "CKSyncEngine.SendChangesOptions.Scope"
path: /documentation/cloudkit/cksyncengine-5sie5/sendchangesoptions/scope-swift.enum
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/sendchangesoptions/scope-swift.enum
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.SendChangesOptions.Scope

*Enumeration*

The scope for sending changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum Scope
```

## Topics

### Enumeration Cases

- [`CKSyncEngine.SendChangesOptions.Scope.all`](scope-swift.enum/all.md) — Send changes for all zones.
- [`CKSyncEngine.SendChangesOptions.Scope.allExcluding(_:)`](scope-swift.enum/allexcluding(__)~cec115.md) — Send changes for all zones except the given set of zones.
- [`CKSyncEngine.SendChangesOptions.Scope.recordIDs(_:)`](scope-swift.enum/recordids(__)~c1c804.md) — Send changes for a specific set of records.
- [`CKSyncEngine.SendChangesOptions.Scope.zoneIDs(_:)`](scope-swift.enum/zoneids(__)~fbe72d.md) — Send changes in a specific set of zones.

### Instance Methods

- [`contains(_:)`](scope-swift.enum/contains(__)-59hve~f00f08.md) — Returns true if the specified record ID is included in this scope.
- [`contains(_:)`](scope-swift.enum/contains(__)-8qiyf~10618d.md) — Returns true if the specified pending record zone change is included in this scope.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
