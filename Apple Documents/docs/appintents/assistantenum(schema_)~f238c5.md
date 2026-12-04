---
title: "AssistantEnum(schema:)"
path: /documentation/appintents/assistantenum(schema:)
url: https://developer.apple.com/documentation/appintents/assistantenum(schema:)
kind: macro
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantEnum(schema:)

*Macro*

A Swift macro you use to make sure your app enum conforms to an assistant schema.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@attached(extension, conformances: AssistantSchemaEnum, names: named(__assistantSchemaEnum)) macro AssistantEnum<T>(schema: T) where T : AssistantSchemas.Enum
```

## See Also

### Deprecated macros

- [`AssistantIntent(schema:)`](assistantintent(schema_)~677b00.md) — A Swift macro you use to make sure your app intent conforms to an assistant schema. *(deprecated)*
- [`AssistantEntity(schema:)`](assistantentity(schema_)~5a8db0.md) — A Swift macro you use to make sure your app entity conforms to an assistant schema. *(deprecated)*
