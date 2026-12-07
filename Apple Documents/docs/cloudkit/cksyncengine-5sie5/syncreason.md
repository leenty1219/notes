---
title: "CKSyncEngine.SyncReason"
path: /documentation/cloudkit/cksyncengine-5sie5/syncreason
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/syncreason
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.SyncReason

*Enumeration*

Describes the reason for a sync operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum SyncReason
```

## Topics

### Sync reasons

- [`CKSyncEngine.SyncReason.scheduled`](syncreason/scheduled.md) — The sync engine automatically scheduled this sync.
- [`CKSyncEngine.SyncReason.manual`](syncreason/manual.md) — A manual sync operation.

### Debugging the reason

- [`description`](syncreason/description.md) — The textual description of the reason that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](syncreason/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing specific attributes

- [`reason`](sendchangescontext/reason.md) — The reason for the send operation.
- [`CKSyncEngineSyncReason`](../cksyncenginesyncreason.md) — Describes the reason for a sync operation.
- [`options`](sendchangescontext/options.md) — The options being used for this attempt to send changes.
- [`CKSyncEngine.SendChangesOptions`](sendchangesoptions.md) — A set of options to use when sending changes to the server.
