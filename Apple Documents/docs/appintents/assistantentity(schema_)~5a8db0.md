---
title: "AssistantEntity(schema:)"
path: /documentation/appintents/assistantentity(schema:)
url: https://developer.apple.com/documentation/appintents/assistantentity(schema:)
kind: macro
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantEntity(schema:)

*Macro*

A Swift macro you use to make sure your app entity conforms to an assistant schema.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@attached(memberAttribute) @attached(extension, conformances: AppEntity, AssistantSchemaEntity, names: named(__assistantSchemaEntity)) macro AssistantEntity<T>(schema: T) where T : AssistantSchemas.Entity
```

## See Also

### Deprecated macros

- [`AssistantIntent(schema:)`](assistantintent(schema_)~677b00.md) — A Swift macro you use to make sure your app intent conforms to an assistant schema. *(deprecated)*
- [`AssistantEnum(schema:)`](assistantenum(schema_)~f238c5.md) — A Swift macro you use to make sure your app enum conforms to an assistant schema. *(deprecated)*
