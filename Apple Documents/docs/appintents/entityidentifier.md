---
title: "EntityIdentifier"
path: /documentation/appintents/entityidentifier
url: https://developer.apple.com/documentation/appintents/entityidentifier
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityIdentifier

*Structure*

A type that uniquely identifies a specific instance of an app entity.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct EntityIdentifier
```

## Overview

The value used should be unique across all entities of the given type. Entities which are relevant across executions of the application should have stable identifiers that persist across executions.

Entities, by default, conform to the [`Identifiable`](../swift/identifiable.md) protocol. Use a type for the `id` that conforms to [`EntityIdentifierConvertible`](entityidentifierconvertible.md). Default implementations for `String`, `UUID` and `Int` are provided.

For example:

```swift
struct Song: AppEntity {
    let id = UUID()
}
```

## Cross-Device Stable Identifiers

For entities that adopt [`SyncableEntity`](syncableentity.md), the framework automatically extracts stable identifiers for cross-device session syncing:

- **Passthrough case**: If your entity’s ID is already stable across devices (like server UUIDs), just adopt [`SyncableEntity`](syncableentity.md) with no other changes. The framework uses your ID as both the local and stable identifier.
- **Mapped case**: If your entity has different local and stable identifiers, use [`SyncableEntityIdentifier`](syncableentityidentifier.md) as your ID type. The framework extracts the stable ID from the wrapper.

Apps never interact with `EntityIdentifier.stableIdentifier` directly - they work with their entity’s ID type (plain types like [`UUID`](../foundation/uuid.md), or [`SyncableEntityIdentifier`](syncableentityidentifier.md) for mapped IDs).

The stable identifier is NOT used for equality or hashing - two `EntityIdentifier` instances are equal if they have the same type and local identifier, regardless of stable identifier value.

## Topics

### Creating an entity identifier

- [`init(for:)`](entityidentifier/init(for_)~a03a81.md) — Creates an identifier for the specified entity.
- [`init(for:identifier:)`](entityidentifier/init(for_identifier_)~977d7e.md) — Creates an `EntityIdentifier` representing an instance of the specified entity type backed by the specified identifier value.
- [`init(activityIdentifier:)`](entityidentifier/init(activityidentifier_)~3e34e3.md)

### Getting the identifier details

- [`identifier`](entityidentifier/identifier.md) — Value uniquely identifying the entity instance within its type.
- [`entityType`](entityidentifier/entitytype.md) — The type of `AppEntity` represented by this identifier
- [`valueMaximumLength`](entityidentifier/valuemaximumlength.md) — Maximum allowed length for the `identifier` value. This is a constraint imposed by the system and thus forces us to truncate the identifier if it exceeds the maximum length.

### Operators

- [`==(_:_:)`](entityidentifier/==(____)~01cdb1.md) — Compares two entity identifiers for equality.

### Instance Methods

- [`hash(into:)`](entityidentifier/hash(into_)~6d50cb.md) — Hashes the entity identifier.

### Type Aliases

- [`EntityIdentifier.Specification`](entityidentifier/specification.md)
- [`EntityIdentifier.UnwrappedType`](entityidentifier/unwrappedtype.md)
- [`EntityIdentifier.ValueType`](entityidentifier/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](entityidentifier/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Entity identity

- [`EntityIdentifierConvertible`](entityidentifierconvertible.md) — An interface for converting between an entity’s identifier and its string representation.
- [`FileEntityIdentifier`](fileentityidentifier.md) — An identifier for an app entity that refers to a document or other file.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`SyncableEntityIdentifier`](syncableentityidentifier.md) — A type-safe wrapper you use to specify different local and stable identifiers for an entity.
- [`AttributedEntityIdentifier`](attributedentityidentifier.md) — A unique identifier for an app entity instance within an application.
- [`AttributedTypeIdentifier`](attributedtypeidentifier.md) — A unique identifier for an app entity or transient app entity type within an application bundle.
- [`AppEntityAnnotatable`](appentityannotatable.md) — An interface that system types adopt and use to manage their relationship to app entities.
