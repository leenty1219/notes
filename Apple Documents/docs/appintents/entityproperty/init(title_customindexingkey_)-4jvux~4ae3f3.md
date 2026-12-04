---
title: "init(title:customIndexingKey:)"
path: /documentation/appintents/entityproperty/init(title:customindexingkey:)-4jvux
url: https://developer.apple.com/documentation/appintents/entityproperty/init(title:customindexingkey:)-4jvux
kind: init
module: App Intents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# init(title:customIndexingKey:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
convenience init(title: LocalizedStringResource, customIndexingKey: CSCustomAttributeKey)
```

## Parameters

- `title`: A word or short phrase summarizing this property.
- `customIndexingKey`: A custom Spotlight attribute set key for this property.
