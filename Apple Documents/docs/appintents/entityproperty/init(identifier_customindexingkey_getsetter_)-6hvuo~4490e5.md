---
title: "init(identifier:customIndexingKey:getSetter:)"
path: /documentation/appintents/entityproperty/init(identifier:customindexingkey:getsetter:)-6hvuo
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:customindexingkey:getsetter:)-6hvuo
kind: init
module: App Intents
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# init(identifier:customIndexingKey:getSetter:)

*Initializer*

Creates an app intent entity property.  Do not call this directly, use @ComputedProperty or @DeferredProperty

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
convenience init<Entity>(identifier: String, customIndexingKey: CSCustomAttributeKey, getSetter: WritableKeyPath<Entity, Value>) where Entity : AppEntity
```

## Parameters

- `identifier`: The identifier of the property
- `customIndexingKey`: A custom Spotlight attribute set key for this property.
- `getSetter`: The getter reference for the property
