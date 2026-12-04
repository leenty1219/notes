---
title: "AppEntity(schema:)"
path: /documentation/appintents/appentity(schema:)
url: https://developer.apple.com/documentation/appintents/appentity(schema:)
kind: macro
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AppEntity(schema:)

*Macro*

A Swift macro you use to make sure your app entity conforms to a schema.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@attached(memberAttribute) @attached(extension, conformances: AppEntity, AssistantSchemaEntity, FileEntity, UniqueAppEntity, URLRepresentableEntity, names: named(__appSchemaEntity)) macro AppEntity<T>(schema: T) where T : AppSchemaEntity
```

## Mentioned in

- [Making actions and content discoverable by Apple Intelligence](making-actions-and-content-discoverable-by-apple-intelligence.md)
- [Getting started with the App Intents framework](getting-started-with-the-app-intents-framework.md)

## See Also

### Markup macros

- [`AppIntent(schema:)`](appintent(schema_)~9355d2.md) — A Swift macro you use to make sure your app intent conforms to an schema.
- [`AppEnum(schema:)`](appenum(schema_)~9e698c.md) — A Swift macro you use to make sure your app enum conforms to a schema.
