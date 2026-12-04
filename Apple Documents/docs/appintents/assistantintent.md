---
title: "AssistantIntent"
path: /documentation/appintents/assistantintent
url: https://developer.apple.com/documentation/appintents/assistantintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AssistantIntent

*Protocol*

An app intent that Siri performs to fulfill a person’s request.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol AssistantIntent : AppIntent
```

## Overview

Don’t adopt this protocol directly, instead use the [`AssistantIntent(schema:)`](assistantintent(schema_)~677b00.md) macro to meet requirements for making your [`AppIntent`](appintent.md) discoverable by Apple Intelligence and Siri.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`AssistantSchemaIntent`](assistantschemaintent.md)

## See Also

### Previous schema types

- [`AssistantEnum`](assistantenum.md) — A value that Apple Intelligence and Siri use to fulfill a person’s request.
- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`AssistantSchemaEntity`](assistantschemaentity.md)
- [`AssistantSchemaIntent`](assistantschemaintent.md)
- [`AssistantSchema`](assistantschema.md) *(deprecated)*
- [`AssistantSchemas`](assistantschemas.md)
