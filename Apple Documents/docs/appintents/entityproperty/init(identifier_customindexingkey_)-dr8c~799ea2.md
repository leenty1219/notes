---
title: "init(identifier:customIndexingKey:)"
path: /documentation/appintents/entityproperty/init(identifier:customindexingkey:)-dr8c
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:customindexingkey:)-dr8c
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(identifier:customIndexingKey:)

*Initializer*

Creates an app intent entity property.  Do not call this directly, use @ComputedProperty or @DeferredProperty

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init(identifier: String, customIndexingKey: CSCustomAttributeKey)
```

## Parameters

- `identifier`: The identifier of the property
- `customIndexingKey`: A custom Spotlight attribute set key for this property.
