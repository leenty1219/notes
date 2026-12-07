---
title: "CKSyncEngine.FetchChangesOptions"
path: /documentation/cloudkit/cksyncengine-5sie5/fetchchangesoptions
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/fetchchangesoptions
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.FetchChangesOptions

*Structure*

A set of options to use when fetching changes from the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct FetchChangesOptions
```

## Topics

### Managing attributes

- [`operationGroup`](fetchchangesoptions/operationgroup.md) — The operation group to use for the underlying CloudKit operations.

### Debugging the options

- [`description`](fetchchangesoptions/description.md) — A textual description of the options that’s suitable for logging.

### Initializers

- [`init(scope:operationGroup:)`](fetchchangesoptions/init(scope_operationgroup_)~c851dd.md) — Creates a new set of fetch changes options.

### Instance Properties

- [`prioritizedZoneIDs`](fetchchangesoptions/prioritizedzoneids.md) — A list of zones that should be prioritized over others while fetching changes.
- [`scope`](fetchchangesoptions/scope-swift.property.md) — The scope in which to fetch changes.

### Enumerations

- [`CKSyncEngine.FetchChangesOptions.Scope`](fetchchangesoptions/scope-swift.enum.md) — The scope for fetching changes from the server.

### Default Implementations

- [CustomStringConvertible Implementations](fetchchangesoptions/customstringconvertible-implementations.md)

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
- [`sendChanges(_:)`](sendchanges(__)~bacb21.md) — Sends pending local changes to the server.
- [`CKSyncEngine.SendChangesOptions`](sendchangesoptions.md) — A set of options to use when sending changes to the server.
