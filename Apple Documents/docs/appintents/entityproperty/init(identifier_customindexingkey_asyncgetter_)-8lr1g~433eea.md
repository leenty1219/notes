---
title: "init(identifier:customIndexingKey:asyncGetter:)"
path: /documentation/appintents/entityproperty/init(identifier:customindexingkey:asyncgetter:)-8lr1g
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:customindexingkey:asyncgetter:)-8lr1g
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(identifier:customIndexingKey:asyncGetter:)

*Initializer*

Creates an app intent entity property.  Do not call this directly, use @Property

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init<Entity>(identifier: String, customIndexingKey: CSCustomAttributeKey, asyncGetter: @escaping @Sendable (Entity) async throws -> Value) where Entity : AppEntity, Value.ValueType == EntityCollection<Entity>
```

## Parameters

- `identifier`: The identifier of the property
- `customIndexingKey`: A custom Spotlight attribute set key for this property.
- `asyncGetter`: The getter reference for the property
