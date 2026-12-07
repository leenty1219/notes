---
title: "AppEnum(schema:)"
path: /documentation/appintents/appenum(schema:)
url: https://developer.apple.com/documentation/appintents/appenum(schema:)
kind: macro
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AppEnum(schema:)

*Macro*

A Swift macro you use to make sure your app enum conforms to a schema.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@attached(extension, conformances: AppEnum, AssistantSchemaEnum, names: named(__appSchemaEnum)) macro AppEnum<T>(schema: T) where T : AppSchemaEnum
```

## Mentioned in

- [Making actions and content discoverable by Apple Intelligence](making-actions-and-content-discoverable-by-apple-intelligence.md)

## See Also

### Markup macros

- [`AppIntent(schema:)`](appintent(schema_)~9355d2.md) — A Swift macro you use to make sure your app intent conforms to an schema.
- [`AppEntity(schema:)`](appentity(schema_)~e694f7.md) — A Swift macro you use to make sure your app entity conforms to a schema.
