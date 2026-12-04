---
title: "AttributedEntityIdentifier"
path: /documentation/appintents/attributedentityidentifier
url: https://developer.apple.com/documentation/appintents/attributedentityidentifier
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AttributedEntityIdentifier

*Structure*

A unique identifier for an app entity instance within an application.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct AttributedEntityIdentifier
```

## Overview

`AttributedEntityIdentifier` combines type and instance information to create a complete identifier that can uniquely identify any app entity instance. This identifier consists of two parts:

1. An entity type identifier that distinguishes different kinds of entities
2. An instance identifier that distinguishes individual instances of the same type

This structure enables the AppIntents framework to reference and retrieve specific entity instances across the system.

## Topics

### Initializers

- [`init(entityType:instanceIdentifier:)`](attributedentityidentifier/init(entitytype_instanceidentifier_)~6e1ddb.md) — Creates an attributed entity identifier with the specified type and instance identifiers.

### Instance Properties

- [`entityType`](attributedentityidentifier/entitytype.md) — The type identifier that defines what kind of entity this is.
- [`instanceIdentifier`](attributedentityidentifier/instanceidentifier.md) — The string that uniquely identifies this specific entity instance.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Entity identity

- [`EntityIdentifier`](entityidentifier.md) — A type that uniquely identifies a specific instance of an app entity.
- [`EntityIdentifierConvertible`](entityidentifierconvertible.md) — An interface for converting between an entity’s identifier and its string representation.
- [`FileEntityIdentifier`](fileentityidentifier.md) — An identifier for an app entity that refers to a document or other file.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`SyncableEntityIdentifier`](syncableentityidentifier.md) — A type-safe wrapper you use to specify different local and stable identifiers for an entity.
- [`AttributedTypeIdentifier`](attributedtypeidentifier.md) — A unique identifier for an app entity or transient app entity type within an application bundle.
- [`AppEntityAnnotatable`](appentityannotatable.md) — An interface that system types adopt and use to manage their relationship to app entities.
