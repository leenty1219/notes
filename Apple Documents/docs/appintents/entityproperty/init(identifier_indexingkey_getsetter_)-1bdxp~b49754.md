---
title: "init(identifier:indexingKey:getSetter:)"
path: /documentation/appintents/entityproperty/init(identifier:indexingkey:getsetter:)-1bdxp
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:indexingkey:getsetter:)-1bdxp
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(identifier:indexingKey:getSetter:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
convenience init<Entity>(identifier: String, indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>, getSetter: WritableKeyPath<Entity, Value>) where Entity : AppEntity
```
