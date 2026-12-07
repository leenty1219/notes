---
title: "init()"
path: /documentation/appintents/entityproperty/init()-6cx8f
url: https://developer.apple.com/documentation/appintents/entityproperty/init()-6cx8f
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init()

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init<Entity>() where Entity : AppEntity, Value.ValueType == EntityCollection<Entity>
```
