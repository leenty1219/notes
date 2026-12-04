---
title: "init(title:)"
path: /documentation/appintents/entityproperty/init(title:)-71itc
url: https://developer.apple.com/documentation/appintents/entityproperty/init(title:)-71itc
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(title:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init<Entity>(title: LocalizedStringResource) where Entity : AppEntity, Value.ValueType == EntityCollection<Entity>
```

## Parameters

- `title`: A word or short phrase summarizing this property.
