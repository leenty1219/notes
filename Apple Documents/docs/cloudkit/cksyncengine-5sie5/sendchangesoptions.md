---
title: "CKSyncEngine.SendChangesOptions"
path: /documentation/cloudkit/cksyncengine-5sie5/sendchangesoptions
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/sendchangesoptions
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.SendChangesOptions

*Structure*

A set of options to use when sending changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct SendChangesOptions
```

## Topics

### Managing attributes

- [`description`](sendchangesoptions/description.md) — A textual description of the options that’s suitable for logging.
- [`operationGroup`](sendchangesoptions/operationgroup.md) — The operation group to use for the underlying CloudKit operations.

### Debugging options

- [`description`](sendchangesoptions/description.md) — A textual description of the options that’s suitable for logging.

### Initializers

- [`init(scope:operationGroup:)`](sendchangesoptions/init(scope_operationgroup_)~c851dd.md) — Creates a new set of send changes options.

### Instance Properties

- [`scope`](sendchangesoptions/scope-swift.property.md) — The scope of the changes to send.

### Enumerations

- [`CKSyncEngine.SendChangesOptions.Scope`](sendchangesoptions/scope-swift.enum.md) — The scope for sending changes to the server.

### Default Implementations

- [CustomStringConvertible Implementations](sendchangesoptions/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Invoking manual sync operations

- [`fetchChanges(_:)`](fetchchanges(__)~bc46f3.md) — Fetches pending remote changes from the server.
- [`CKSyncEngine.FetchChangesOptions`](fetchchangesoptions.md) — A set of options to use when fetching changes from the server.
- [`sendChanges(_:)`](sendchanges(__)~bacb21.md) — Sends pending local changes to the server.
