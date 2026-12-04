---
title: "init(identifier:getter:)"
path: /documentation/appintents/entityproperty/init(identifier:getter:)-9b7ss
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:getter:)-9b7ss
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(identifier:getter:)

*Initializer*

Creates an app intent entity property.  Do not call this directly, use @ComputedProperty or @DeferredProperty

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init<Entity>(identifier: String, getter: KeyPath<Entity, Value>) where Entity : AppEntity
```

## Parameters

- `identifier`: The identifier of the property
- `getter`: The getter reference for the property
