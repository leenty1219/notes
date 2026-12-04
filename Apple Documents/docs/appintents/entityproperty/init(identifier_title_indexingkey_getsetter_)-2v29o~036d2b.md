---
title: "init(identifier:title:indexingKey:getSetter:)"
path: /documentation/appintents/entityproperty/init(identifier:title:indexingkey:getsetter:)-2v29o
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:title:indexingkey:getsetter:)-2v29o
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(identifier:title:indexingKey:getSetter:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
convenience init<Entity>(identifier: String, title: LocalizedStringResource, indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>, getSetter: WritableKeyPath<Entity, Value>) where Entity : AppEntity
```
