---
title: "CKSyncEngine.SendChangesContext"
path: /documentation/cloudkit/cksyncengine-5sie5/sendchangescontext
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/sendchangescontext
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.SendChangesContext

*Structure*

The context of an attempt to send changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct SendChangesContext
```

## Overview

A sync engine has two ways to send changes to iCloud — periodically, in cooperation with the system scheduler, and manually, whenever your app invokes the [`sendChanges(_:)`](sendchanges(__)~bacb21.md) method. This type provides information about a single attempt to send changes that includes both the reason for the attempt and any additional options in use by the attempt.

## Topics

### Accessing specific attributes

- [`reason`](sendchangescontext/reason.md) — The reason for the send operation.
- [`CKSyncEngine.SyncReason`](syncreason.md) — Describes the reason for a sync operation.
- [`CKSyncEngineSyncReason`](../cksyncenginesyncreason.md) — Describes the reason for a sync operation.
- [`options`](sendchangescontext/options.md) — The options being used for this attempt to send changes.
- [`CKSyncEngine.SendChangesOptions`](sendchangesoptions.md) — A set of options to use when sending changes to the server.

### Debugging the context

- [`description`](sendchangescontext/description.md) — The textual description of the context that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](sendchangescontext/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sending changes

- [`nextRecordZoneChangeBatch(_:syncEngine:)`](../cksyncenginedelegate-1q7g8/nextrecordzonechangebatch(__syncengine_)~acfac5.md) — Asks the delegate to provide the next set of record changes to send to the server.
- [`CKSyncEngine.RecordZoneChangeBatch`](recordzonechangebatch.md) — A type that contains the record changes for a single send operation.
