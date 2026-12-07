---
title: "init(customIndexingKey:)"
path: /documentation/appintents/entityproperty/init(customindexingkey:)-7potr
url: https://developer.apple.com/documentation/appintents/entityproperty/init(customindexingkey:)-7potr
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(customIndexingKey:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init<Entity>(customIndexingKey: CSCustomAttributeKey) where Entity : AppEntity, Value.ValueType == EntityCollection<Entity>
```

## Parameters

- `customIndexingKey`: A custom Spotlight attribute set key for this property.
