---
title: "AssistantSchemas.BrowserEntity"
path: /documentation/appintents/assistantschemas/browserentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/browserentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.BrowserEntity

*Protocol*

Assistant schema conformance for app entities that describe data for web browsing functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol BrowserEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`bookmark`](browserentity/bookmark.md) — The app entity describes a bookmark. *(deprecated)*
- [`tab`](browserentity/tab.md) — The app entity describes a browser tab. *(deprecated)*
- [`window`](browserentity/window.md) — The app entity describes a browser window. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
