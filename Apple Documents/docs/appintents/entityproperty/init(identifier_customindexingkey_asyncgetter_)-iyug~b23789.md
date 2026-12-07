---
title: "init(identifier:customIndexingKey:asyncGetter:)"
path: /documentation/appintents/entityproperty/init(identifier:customindexingkey:asyncgetter:)-iyug
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:customindexingkey:asyncgetter:)-iyug
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(identifier:customIndexingKey:asyncGetter:)

*Initializer*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init<Entity>(identifier: String, customIndexingKey: CSCustomAttributeKey, asyncGetter: @escaping @Sendable (Entity) async throws -> Value) where Entity : AppEntity
```
