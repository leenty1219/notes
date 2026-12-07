---
title: "init(identifier:title:indexingKey:getter:)"
path: /documentation/appintents/entityproperty/init(identifier:title:indexingkey:getter:)-6syih
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:title:indexingkey:getter:)-6syih
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(identifier:title:indexingKey:getter:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
convenience init<Entity>(identifier: String, title: LocalizedStringResource, indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>, getter: KeyPath<Entity, Value>) where Entity : AppEntity
```
