---
title: "AssistantSchemaEntity"
path: /documentation/appintents/assistantschemaentity
url: https://developer.apple.com/documentation/appintents/assistantschemaentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AssistantSchemaEntity

*Protocol*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol AssistantSchemaEntity : AssistantEntity
```

## Topics

### Type Properties

- [`isAssistantOnly`](assistantschemaentity/isassistantonly.md)

## Relationships

### Inherits From

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Previous schema types

- [`AssistantEnum`](assistantenum.md) — A value that Apple Intelligence and Siri use to fulfill a person’s request.
- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`AssistantIntent`](assistantintent.md) — An app intent that Siri performs to fulfill a person’s request.
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`AssistantSchemaIntent`](assistantschemaintent.md)
- [`AssistantSchema`](assistantschema.md) *(deprecated)*
- [`AssistantSchemas`](assistantschemas.md)
