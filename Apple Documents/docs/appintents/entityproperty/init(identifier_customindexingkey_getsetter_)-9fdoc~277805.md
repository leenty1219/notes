---
title: "init(identifier:customIndexingKey:getSetter:)"
path: /documentation/appintents/entityproperty/init(identifier:customindexingkey:getsetter:)-9fdoc
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:customindexingkey:getsetter:)-9fdoc
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(identifier:customIndexingKey:getSetter:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
convenience init<Entity>(identifier: String, customIndexingKey: CSCustomAttributeKey, getSetter: WritableKeyPath<Entity, Value>) where Entity : AppEntity
```
