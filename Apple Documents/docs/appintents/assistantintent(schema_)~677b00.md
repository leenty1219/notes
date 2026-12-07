---
title: "AssistantIntent(schema:)"
path: /documentation/appintents/assistantintent(schema:)
url: https://developer.apple.com/documentation/appintents/assistantintent(schema:)
kind: macro
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantIntent(schema:)

*Macro*

A Swift macro you use to make sure your app intent conforms to an assistant schema.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@attached(memberAttribute) @attached(extension, conformances: AssistantSchemaIntent, ShowInAppSearchResultsIntent, names: named(__assistantSchemaIntent)) macro AssistantIntent<T>(schema: T) where T : AssistantSchemas.Intent
```

## See Also

### Deprecated macros

- [`AssistantEntity(schema:)`](assistantentity(schema_)~5a8db0.md) — A Swift macro you use to make sure your app entity conforms to an assistant schema. *(deprecated)*
- [`AssistantEnum(schema:)`](assistantenum(schema_)~f238c5.md) — A Swift macro you use to make sure your app enum conforms to an assistant schema. *(deprecated)*
