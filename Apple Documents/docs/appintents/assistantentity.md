---
title: "AssistantEntity"
path: /documentation/appintents/assistantentity
url: https://developer.apple.com/documentation/appintents/assistantentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AssistantEntity

*Protocol*

An app entity that Apple Intelligence can discover to fulfill a person’s request.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol AssistantEntity : AppEntity
```

## Overview

Don’t adopt this protocol directly, instead use the [`AssistantEntity(schema:)`](assistantentity(schema_)~5a8db0.md) macro to meet requirements for making your [`AppEntity`](appentity.md) discoverable by Apple Intelligence and Siri.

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

### Inherited By

- [`AssistantSchemaEntity`](assistantschemaentity.md)

## See Also

### Previous schema types

- [`AssistantEnum`](assistantenum.md) — A value that Apple Intelligence and Siri use to fulfill a person’s request.
- [`AssistantIntent`](assistantintent.md) — An app intent that Siri performs to fulfill a person’s request.
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`AssistantSchemaEntity`](assistantschemaentity.md)
- [`AssistantSchemaIntent`](assistantschemaintent.md)
- [`AssistantSchema`](assistantschema.md) *(deprecated)*
- [`AssistantSchemas`](assistantschemas.md)
