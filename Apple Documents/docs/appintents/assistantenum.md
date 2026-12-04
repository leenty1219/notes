---
title: "AssistantEnum"
path: /documentation/appintents/assistantenum
url: https://developer.apple.com/documentation/appintents/assistantenum
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AssistantEnum

*Protocol*

A value that Apple Intelligence and Siri use to fulfill a person’s request.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol AssistantEnum : AppEnum
```

## Overview

Don’t adopt this protocol directly, instead use the [`AssistantEnum(schema:)`](assistantenum(schema_)~f238c5.md) macro to meet requirements for making your [`AppEnum`](appenum.md) discoverable by Apple Intelligence and Siri.

## Relationships

### Inherits From

- [`AppEnum`](appenum.md) — An interface to express that a custom type has a predefined, static set of values.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

### Inherited By

- [`AssistantSchemaEnum`](assistantschemaenum.md)

## See Also

### Previous schema types

- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`AssistantIntent`](assistantintent.md) — An app intent that Siri performs to fulfill a person’s request.
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`AssistantSchemaEntity`](assistantschemaentity.md)
- [`AssistantSchemaIntent`](assistantschemaintent.md)
- [`AssistantSchema`](assistantschema.md) *(deprecated)*
- [`AssistantSchemas`](assistantschemas.md)
