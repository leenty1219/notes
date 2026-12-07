---
title: "CKSyncEngine.Configuration"
path: /documentation/cloudkit/cksyncengine-5sie5/configuration
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/configuration
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Configuration

*Structure*

A type that configures the attributes and behavior of a sync engine.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct Configuration
```

## Topics

### Creating configurations

- [`init(database:stateSerialization:delegate:)`](configuration/init(database_stateserialization_delegate_)~4fb126.md) — Creates a configuration for the specified database and serialized state.

### Handling record changes

- [`delegate`](configuration/delegate.md) — The object that provides the records to sync and handles any related events.
- [`CKSyncEngineDelegate`](../cksyncenginedelegate-1q7g8.md) — An interface for providing record data to a sync engine and customizing that engine’s behavior.

### Managing attributes

- [`automaticallySync`](configuration/automaticallysync.md) — A Boolean value that determines whether the engine syncs automatically.
- [`database`](configuration/database.md) — The associated database.
- [`subscriptionID`](configuration/subscriptionid.md) — The subscription identifier for the associated database.
- [`stateSerialization`](configuration/stateserialization.md) — The sync engine’s serialized state.

### Debugging the configuration

- [`description`](configuration/description.md) — A textual description of the configuration that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](configuration/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a sync engine

- [`init(_:)`](init(__)~00a2b9.md) — Creates a sync engine with the specified configuration.
