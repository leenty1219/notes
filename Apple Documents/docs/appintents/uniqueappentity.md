---
title: "UniqueAppEntity"
path: /documentation/appintents/uniqueappentity
url: https://developer.apple.com/documentation/appintents/uniqueappentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# UniqueAppEntity

*Protocol*

An AppEntity subtype for entities that only have a single instance.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol UniqueAppEntity : AppEntity where Self.DefaultQuery : UniqueAppEntityQuery
```

## Overview

If an entity type only ever has one value, use the `UniqueAppEntity` protocol and the related `UniqueAppEntityQuery`.  For example, app-global settings might be represented using an entity of this type.  The protocols will implement several required methods for you and allow the system to present the entity differently in some contexts.  For example, Shortcuts will not generate a “Find” action for that entity type.

An entity conforming to `UniqueAppEntity` must have a `defaultQuery` type that conforms to `UniqueAppEntityQuery`, which has a single required method, `uniqueEntity`, and uses that to provide implementations of the other required query methods.  If you require a separate query definition, such as because it uses `@Dependency`, it would look like this:

```swift
struct MyEntity: UniqueAppEntity {
    static var defaultQuery = MyQuery()
}

struct MyQuery: UniqueAppEntityQuery {
    typealias Entity = MyEntity

    func uniqueEntity() -> Entity { ... }
}
```

If your query type has no requirements other than the `uniqueEntity` method, you may use the simplified `UniqueAppEntityProvider` type, like this:

```swift
struct MyEntity: UniqueAppEntity {
    static var defaultQuery = UniqueAppEntityProvider {
        ...
    }
}
```

The provider instance will call the supplied block to get the entity value when needed.

An entity that will only ever have one value, such as global settings.

## Relationships

### Inherits From

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### App entity types

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`FileEntity`](fileentity.md) — An entity that refers to a document or other file.
- [`IndexedEntity`](indexedentity.md) — An interface that allows you to include an entity in your app’s Spotlight index.
- [`SyncableEntity`](syncableentity.md) — An interface that indicates your entity has an identifier that’s consistent across devices.
- [`TransientAppEntity`](transientappentity.md) — A type that represents a transient model object which exposes its interface to App Intents via properties. Note that `TransientAppEntity` types are not meant to be queried.
- [`OwnershipProvidingEntity`](ownershipprovidingentity.md) — A type that provides the system with ownership and sharing context for an app entity.
- [`UnionValue()`](unionvalue().md)
- [`AppUnionValue`](appunionvalue.md) — A protocol that provides nominal type identity and metadata for union values.
- [`AppUnionValueCasesProviding`](appunionvaluecasesproviding.md) — A protocol for the cases enumeration of an `AppUnionValue`.
