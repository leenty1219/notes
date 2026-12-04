---
title: "init(title:customIndexingKey:)"
path: /documentation/appintents/entityproperty/init(title:customindexingkey:)-646pr
url: https://developer.apple.com/documentation/appintents/entityproperty/init(title:customindexingkey:)-646pr
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(title:customIndexingKey:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init<Entity>(title: LocalizedStringResource, customIndexingKey: CSCustomAttributeKey) where Entity : AppEntity, Value.ValueType == EntityCollection<Entity>
```

## Parameters

- `title`: A word or short phrase summarizing this property.
- `customIndexingKey`: A custom Spotlight attribute set key for this property.
