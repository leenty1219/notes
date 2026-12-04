---
title: "AppIntent(schema:)"
path: /documentation/appintents/appintent(schema:)
url: https://developer.apple.com/documentation/appintents/appintent(schema:)
kind: macro
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AppIntent(schema:)

*Macro*

A Swift macro you use to make sure your app intent conforms to an schema.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@attached(memberAttribute) @attached(extension, conformances: AppIntent, AssistantSchemaIntent, ShowInAppSearchResultsIntent, OpenIntent, DeleteIntent, AudioPlaybackIntent, AudioRecordingIntent, LiveActivityIntent, URLRepresentableIntent, names: named(__appSchemaIntent)) macro AppIntent<T>(schema: T) where T : AppSchemaIntent
```

## Mentioned in

- [Getting started with the App Intents framework](getting-started-with-the-app-intents-framework.md)
- [Making actions and content discoverable by Apple Intelligence](making-actions-and-content-discoverable-by-apple-intelligence.md)

## See Also

### Markup macros

- [`AppEntity(schema:)`](appentity(schema_)~e694f7.md) — A Swift macro you use to make sure your app entity conforms to a schema.
- [`AppEnum(schema:)`](appenum(schema_)~9e698c.md) — A Swift macro you use to make sure your app enum conforms to a schema.
